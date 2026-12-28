#[derive(Clone, Copy, Debug)]
enum Form {
    Block,
    Rod(f32),
    Ball,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Part {
    form: Form,
    at: [f32; 3],
    size: [f32; 3],
    colour: u32,
}

const fn part(form: Form, at: [f32; 3], size: [f32; 3], colour: u32) -> Part {
    Part {
        form,
        at,
        size,
        colour,
    }
}

pub(crate) const fn block(at: [f32; 3], size: [f32; 3], colour: u32) -> Part {
    part(Form::Block, at, size, colour)
}

pub(crate) const fn rod(at: [f32; 3], size: [f32; 3], colour: u32) -> Part {
    part(Form::Rod(1.0), at, size, colour)
}

pub(crate) const fn cone(at: [f32; 3], size: [f32; 3], colour: u32) -> Part {
    part(Form::Rod(0.35), at, size, colour)
}

pub(crate) const fn ball(at: [f32; 3], size: [f32; 3], colour: u32) -> Part {
    part(Form::Ball, at, size, colour)
}

#[cfg(feature = "dev")]
pub(crate) fn bytes(parts: &[Part]) -> Vec<u8> {
    let one = |part: &Part| {
        let top = match part.form {
            Form::Block => -1.0,
            Form::Rod(top) => top,
            Form::Ball => -2.0,
        };
        let numbers = part.at.into_iter().chain(part.size).chain([top]);
        let numbers = numbers.flat_map(f32::to_le_bytes);
        numbers.chain(part.colour.to_le_bytes()).collect::<Vec<_>>()
    };
    parts.iter().flat_map(one).collect()
}
