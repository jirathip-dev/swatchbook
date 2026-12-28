use swatchbook_story::Dial;

const FEW: i64 = 10;

pub(super) fn is_switch(dial: &Dial) -> bool {
    dial.least == 0 && dial.most <= 1
}

fn fits(dial: &Dial, value: i64) -> bool {
    dial.least <= value && value <= dial.most
}

pub(super) fn step(dial: &Dial, by: i64) -> Option<i64> {
    let to = dial.value.saturating_add(by);
    let nearest = to.min(dial.most).max(dial.least);
    (nearest != dial.value).then_some(nearest)
}

pub(super) fn typed(dial: &Dial, text: &str) -> Result<i64, String> {
    let plain = text.trim().replace('\u{2212}', "-");
    let value = plain.parse().ok().filter(|value| fits(dial, *value));
    value.ok_or_else(|| format!("Type a number from {} to {}.", dial.least, dial.most))
}

pub(super) fn values(dial: &Dial) -> Vec<i64> {
    if dial.most.saturating_sub(dial.least) > FEW {
        return Vec::new();
    }
    (dial.least..=dial.most).collect()
}

pub(super) fn told(dial: &Dial) -> String {
    if dial.least == 0 {
        format!("{} of {}", dial.value, dial.most)
    } else {
        dial.value.to_string()
    }
}

#[cfg(test)]
mod tests;
