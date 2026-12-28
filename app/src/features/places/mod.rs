use std::collections::{BTreeMap, BTreeSet};

use swatchbook::{Book, Entry, Link, Reference, Way};
use swatchbook_story::{BESIDE, CARD, CHAPTER};
use swatchbook_wire::Edition;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Place {
    pub(crate) at: Reference,
    pub(crate) name: String,
    site: Option<Reference>,
    has: BTreeMap<String, BTreeSet<Reference>>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Places {
    pub(crate) kinds: Vec<String>,
    pub(crate) all: Vec<Place>,
    pub(crate) rest: Option<Place>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Listed {
    pub(crate) place: Reference,
    pub(crate) kind: String,
}

impl Place {
    fn new(name: &str) -> Self {
        Self {
            at: named(name),
            name: name.to_owned(),
            site: None,
            has: BTreeMap::new(),
        }
    }

    pub(crate) fn of(&self, kind: &str) -> Option<&BTreeSet<Reference>> {
        self.has.get(kind)
    }

    pub(crate) fn count(&self, kind: &str) -> usize {
        self.of(kind).map_or(0, BTreeSet::len)
    }

    pub(crate) fn total(&self) -> usize {
        self.has.values().map(BTreeSet::len).sum()
    }
}

fn named(name: &str) -> Reference {
    Reference::near(BESIDE, &name.replace('/', "-"))
}

fn is(at: &Reference, entry: &Entry, place: &Reference) -> bool {
    named(&entry.title) == *place || named(at.name()) == *place
}

fn lies_at(link: &Link) -> bool {
    matches!(link.way, Way::None | Way::From) && link.note.is_empty()
}

impl Places {
    pub(crate) fn new(edition: &Edition) -> Self {
        let book = &edition.book;
        let mut places = Self::default();
        let kinds = || {
            book.kinds()
                .filter(|kind| kind.id != CARD && kind.id != CHAPTER)
        };
        let entries = || kinds().flat_map(|kind| book.of(&kind.id));
        for (_, entry) in entries().filter(|(_, entry)| !entry.group.is_empty()) {
            places.add(&entry.group);
        }
        let sites = places.sites(edition);
        let kind = sites.keys().next().map(|at| at.kind().to_owned());
        let mut rest = Place::new("In no place");
        for (at, entry) in entries().filter(|(at, _)| Some(at.kind()) != kind.as_deref()) {
            let home = home(entry, &sites);
            if home.is_empty() {
                let all = rest.has.entry(at.kind().to_owned()).or_default();
                all.insert(at.clone());
            }
            for place in home {
                if let Some(own) = places.all.iter_mut().find(|own| own.at == place) {
                    let all = own.has.entry(at.kind().to_owned()).or_default();
                    all.insert(at.clone());
                }
            }
        }
        places.kinds = columns(edition, &places.all);
        rest.has.retain(|kind, _| places.kinds.contains(kind));
        places.rest = Some(rest).filter(|rest| rest.total() > 0);
        places
            .all
            .sort_by_key(|place| (place.total(), place.has.len()));
        places
    }

    fn add(&mut self, name: &str) -> Reference {
        let place = Place::new(name);
        let at = place.at.clone();
        if self.all.iter().all(|own| own.at != at) {
            self.all.push(place);
        }
        at
    }

    fn sites(&mut self, edition: &Edition) -> BTreeMap<Reference, Reference> {
        let book: &Book = &edition.book;
        let steps = |id: &String| edition.talks.contains(id) || edition.more.contains(id);
        let same = |id: &str| {
            let known = |place: &&Place| book.of(id).any(|(at, own)| is(at, own, &place.at));
            self.all.iter().filter(known).count()
        };
        let mut kinds: Vec<_> = book.kinds().filter(|kind| !steps(&kind.id)).collect();
        kinds.sort_by_key(|kind| std::cmp::Reverse(same(&kind.id)));
        let most = kinds.first().filter(|kind| {
            let same = same(&kind.id);
            same > 0 && same * 2 >= self.all.len()
        });
        let Some(kind) = most else {
            return BTreeMap::new();
        };
        let site = |(at, entry): (&Reference, &Entry)| {
            let known = self.all.iter().find(|place| is(at, entry, &place.at));
            let known = known.map(|place| place.at.clone());
            let title = if entry.title.is_empty() {
                at.name()
            } else {
                &entry.title
            };
            let place = known.unwrap_or_else(|| self.add(title));
            if let Some(own) = self.all.iter_mut().find(|own| own.at == place) {
                own.site.get_or_insert_with(|| at.clone());
            }
            (at.clone(), place)
        };
        book.of(&kind.id).map(site).collect()
    }

    pub(crate) fn place(&self, at: &Reference) -> Option<&Place> {
        let mut all = self.all.iter().chain(&self.rest);
        all.find(|place| place.at == *at)
    }

    pub(crate) fn name_of(&self, at: &Reference) -> Option<&str> {
        self.home_of(at).map(|home| home.name.as_str())
    }

    pub(crate) fn site_of(&self, at: &Reference) -> Option<&Reference> {
        self.home_of(at)?.site.as_ref()
    }

    fn home_of(&self, at: &Reference) -> Option<&Place> {
        let here = |place: &&Place| place.of(at.kind()).is_some_and(|all| all.contains(at));
        let mut homes = self.all.iter().filter(here);
        homes.next().filter(|_| homes.next().is_none())
    }

    pub(crate) fn holds(&self, listed: &Listed, at: &Reference) -> bool {
        let place = self.place(&listed.place);
        let all = place.and_then(|place| place.of(&listed.kind));
        all.is_some_and(|all| all.contains(at))
    }
}

fn home(entry: &Entry, sites: &BTreeMap<Reference, Reference>) -> BTreeSet<Reference> {
    if !entry.group.is_empty() {
        return BTreeSet::from([named(&entry.group)]);
    }
    let links = entry.links().map(|(_, link)| link);
    let links = links.filter(|link| lies_at(link));
    links
        .filter_map(|link| sites.get(&link.to).cloned())
        .collect()
}

fn columns(edition: &Edition, all: &[Place]) -> Vec<String> {
    let story = edition.talks.iter().chain(&edition.more);
    let kinds = edition.book.kinds().map(|kind| &kind.id);
    let mut columns: Vec<String> = Vec::new();
    for kind in story.chain(kinds) {
        if !columns.contains(kind) && all.iter().any(|place| place.count(kind) > 0) {
            columns.push(kind.clone());
        }
    }
    columns
}

#[cfg(test)]
mod tests;
