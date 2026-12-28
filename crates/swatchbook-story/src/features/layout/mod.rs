use std::collections::{BTreeMap, BTreeSet};

use swatchbook::Reference;

use crate::{Road, Stop};

const SWEEPS: usize = 6;

type Next<'a> = BTreeMap<&'a Reference, Vec<&'a Reference>>;

pub(crate) fn place(stops: Vec<Reference>, roads: &[Road]) -> Vec<Stop> {
    let ahead = ahead(&stops, roads);
    let columns = columns(&stops, &ahead);
    let mut rows: BTreeMap<u16, Vec<&Reference>> = BTreeMap::new();
    for stop in &stops {
        let column = columns.get(stop).copied().unwrap_or_default();
        rows.entry(column).or_default().push(stop);
    }
    untangle(&mut rows, &ahead);
    let mut spots = BTreeMap::new();
    for (column, stops) in rows {
        for (row, stop) in (0..).zip(stops) {
            spots.insert(stop.clone(), (column, row));
        }
    }
    let spot = |at: Reference| {
        let (column, row) = spots.get(&at).copied().unwrap_or_default();
        Stop { at, column, row }
    };
    stops.into_iter().map(spot).collect()
}

fn ahead<'a>(stops: &'a [Reference], roads: &'a [Road]) -> Next<'a> {
    let mut next: Next = BTreeMap::new();
    for road in roads {
        next.entry(&road.from).or_default().push(&road.to);
    }
    let entered: BTreeSet<_> = roads.iter().map(|road| &road.to).collect();
    let (later, first): (Vec<_>, Vec<_>) = stops.iter().partition(|stop| entered.contains(stop));
    let mut ahead = Next::new();
    let (mut open, mut done) = (BTreeSet::new(), BTreeSet::new());
    for start in first.into_iter().chain(later) {
        let mut path = vec![(start, 0)];
        while let Some((at, tried)) = path.pop() {
            if tried == 0 && !done.contains(at) {
                open.insert(at);
            }
            match next.get(at).and_then(|next| next.get(tried)) {
                Some(to) if !done.contains(at) => {
                    path.push((at, tried + 1));
                    if !open.contains(to) {
                        ahead.entry(at).or_default().push(*to);
                        path.push((to, 0));
                    }
                }
                _ => {
                    open.remove(at);
                    done.insert(at);
                }
            }
        }
    }
    ahead
}

fn columns<'a>(stops: &'a [Reference], ahead: &Next<'a>) -> BTreeMap<&'a Reference, u16> {
    let mut columns: BTreeMap<_, _> = stops.iter().map(|stop| (stop, 0)).collect();
    let mut next: Vec<_> = stops.iter().collect();
    while let Some(at) = next.pop() {
        let column = columns.get(at).copied().unwrap_or_default() + 1;
        for to in ahead.get(at).into_iter().flatten() {
            if columns.get(to).is_some_and(|own| *own < column) {
                columns.insert(to, column);
                next.push(to);
            }
        }
    }
    columns
}

fn untangle<'a>(rows: &mut BTreeMap<u16, Vec<&'a Reference>>, ahead: &Next<'a>) {
    let mut beside: Next = BTreeMap::new();
    for (from, all) in ahead {
        for to in all {
            beside.entry(from).or_default().push(to);
            beside.entry(to).or_default().push(from);
        }
    }
    let mut spots = BTreeMap::new();
    for stops in rows.values() {
        number(stops, &mut spots);
    }
    for _ in 0..SWEEPS {
        for stops in rows.values_mut() {
            let mean = |stop: &&Reference| {
                let own = spots.get(stop).copied().unwrap_or_default();
                let near = beside.get(stop).into_iter().flatten();
                let near = near.filter_map(|near| spots.get(near).copied());
                let (sum, count) = near.fold((0.0, 0.0), |(sum, n), row| (sum + row, n + 1.0));
                if count > 0.0 { sum / count } else { own }
            };
            stops.sort_by(|a, b| mean(a).total_cmp(&mean(b)));
            number(stops, &mut spots);
        }
    }
}

fn number<'a>(stops: &[&'a Reference], spots: &mut BTreeMap<&'a Reference, f32>) {
    for (row, stop) in (0u16..).zip(stops) {
        spots.insert(stop, f32::from(row));
    }
}

#[cfg(test)]
mod tests;
