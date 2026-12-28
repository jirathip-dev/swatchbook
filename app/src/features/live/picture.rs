use std::sync::{Arc, Mutex, PoisonError};

use gpui::{Bounds, Pixels, RenderImage, Window};
use swatchbook::Reference;
use swatchbook_wire::Frame;

pub(crate) struct Picture {
    pub(super) at: Reference,
    pub(super) number: u64,
    image: Arc<RenderImage>,
}

#[derive(Default)]
struct Latest {
    picture: Option<Picture>,
    came: u32,
}

#[derive(Default)]
pub(crate) struct Slot(Mutex<Latest>);

pub(super) fn turned(mut pixels: Vec<u8>) -> Vec<u8> {
    for [red, _, blue, _] in pixels.as_chunks_mut::<4>().0 {
        std::mem::swap(red, blue);
    }
    pixels
}

impl Slot {
    pub(crate) fn put(&self, frame: Frame) {
        let [wide, high] = frame.size;
        let Some(buffer) = image::RgbaImage::from_raw(wide, high, turned(frame.pixels)) else {
            return;
        };
        let image = RenderImage::new([image::Frame::new(buffer)]);
        let mut latest = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        latest.came += 1;
        latest.picture = Some(Picture {
            at: frame.at,
            number: frame.number,
            image: Arc::new(image),
        });
    }

    pub(super) fn take(&self) -> (u32, Option<Picture>) {
        let mut latest = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (std::mem::take(&mut latest.came), latest.picture.take())
    }
}

impl Picture {
    pub(super) fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let image = self.image.clone();
        drop(window.paint_image(bounds, bounds, gpui::Corners::default(), image, 0, false));
    }

    pub(super) fn drop_from(self, window: &mut Window) {
        drop(window.drop_image(self.image));
    }
}
