use gpui::{
    App, Bounds, KeyBinding, Menu, MenuItem, TitlebarOptions, Window, WindowBounds, WindowOptions,
    actions, prelude::*, px, size,
};

use super::Shell;
use crate::features::theme::Wanted;

actions!(swatchbook, [Quit, Hide, Minimise, Close]);

#[derive(Default)]
pub(super) struct Asked {
    pub(super) go: Option<String>,
    pub(super) theme: Wanted,
    pub(super) size: Option<[f32; 2]>,
    pub(super) home: Option<String>,
}

fn asked(mut words: impl Iterator<Item = String>) -> Asked {
    let mut asked = Asked::default();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--light" => asked.theme = Wanted::Light,
            "--dark" => asked.theme = Wanted::Dark,
            "--home" => asked.home = words.next(),
            "--size" => {
                let size = words.next().unwrap_or_default();
                let sides = size.split_once('x').map(|(a, b)| (a.parse(), b.parse()));
                asked.size = sides.and_then(|(wide, high)| Some([wide.ok()?, high.ok()?]));
            }
            option if option.starts_with('-') => {}
            _ => asked.go = Some(word),
        }
    }
    asked
}

fn in_front(cx: &mut App, act: impl FnOnce(&mut Window) + 'static) {
    cx.defer(|cx| {
        if let Some(window) = cx.active_window() {
            window.update(cx, |_, window, _| act(window)).ok();
        }
    });
}

fn menus(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &Minimise, cx| in_front(cx, |window| window.minimize_window()));
    cx.on_action(|_: &Close, cx| in_front(cx, Window::remove_window));
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("ctrl-q", Quit, None),
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("cmd-m", Minimise, None),
        KeyBinding::new("cmd-w", Close, None),
    ]);
    cx.set_menus([
        Menu::new("Swatchbook").items([
            MenuItem::action("Hide Swatchbook", Hide),
            MenuItem::separator(),
            MenuItem::action("Quit Swatchbook", Quit),
        ]),
        Menu::new("Window").items([
            MenuItem::action("Minimise", Minimise),
            MenuItem::action("Close", Close),
        ]),
    ]);
}

pub(crate) fn start() {
    let asked = asked(std::env::args().skip(1));
    gpui_platform::application().run(move |cx| {
        menus(cx);
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        open(asked, cx);
        cx.activate(true);
    });
}

fn open(asked: Asked, cx: &mut App) {
    let [wide, high] = asked.size.unwrap_or([1280.0, 800.0]);
    let bounds = Bounds::centered(None, size(px(wide), px(high)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(900.0), px(560.0))),
        titlebar: Some(TitlebarOptions {
            title: Some("Swatchbook".into()),
            ..TitlebarOptions::default()
        }),
        app_id: Some("swatchbook".to_owned()),
        ..WindowOptions::default()
    };
    let opening = cx.open_window(options, move |window, cx| {
        cx.new(|cx| Shell::new(asked, window, cx))
    });
    cx.spawn(async move |cx| {
        if let Err(fault) = opening.await {
            drop(std::io::Write::write_all(
                &mut std::io::stderr(),
                format!("Swatchbook can't open a window: {fault}\n").as_bytes(),
            ));
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
}

#[cfg(test)]
mod tests;
