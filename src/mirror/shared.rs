//! What the screen shows, turned as the glass is, and what each one that looks at it has not seen yet.
use crate::bare::{Area, Geometry};
use crate::pictures::{Pixel, Size};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Mutex, MutexGuard, PoisonError};

pub struct Shared {
    geometry: Geometry,
    state: Mutex<State>,
}

struct State {
    /// Row by row of the glass.
    glass: Vec<Pixel>,
    is_dark: bool,
    /// What has changed for each viewer since the last time it asked.
    viewers: HashMap<u64, Option<Area>>,
    next_viewer: u64,
}

/// What is new for a viewer.
#[derive(PartialEq, Debug)]
pub struct Update {
    /// The screen is off.
    pub is_dark: bool,
    /// Where, and its pixels, as they are seen. None if nothing has changed.
    pub change: Option<(Area, Vec<Pixel>)>,
}

impl Shared {
    pub fn new(geometry: Geometry) -> Shared {
        let (width, height) = geometry.size();
        let glass = vec![0; width * height];
        Shared {
            geometry,
            state: Mutex::new(State { glass, is_dark: false, viewers: HashMap::new(), next_viewer: 0 }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn size(&self) -> Size {
        let (width, height) = self.geometry.size();
        Size { width, height }
    }

    /// pixels: those of the whole screen, of which only this area has changed. Returns the rows of the
    /// glass where it is.
    pub fn show(&self, pixels: &[Pixel], area: Area) -> Range<usize> {
        let mut state = self.lock();
        let rows = self.geometry.turn(pixels, area, &mut state.glass);
        for change in state.viewers.values_mut() {
            *change = Some(change.map_or(area, |change| change.union(area)));
        }
        rows
    }

    /// Everything that is on the glass.
    pub fn read<T>(&self, reader: impl FnOnce(&[Pixel]) -> T) -> T {
        reader(&self.lock().glass)
    }

    pub fn set_dark(&self, is_dark: bool) {
        self.lock().is_dark = is_dark;
    }

    /// For it, everything is new.
    pub fn add_viewer(&self) -> u64 {
        let mut state = self.lock();
        let id = state.next_viewer;
        state.next_viewer += 1;
        let Size { width, height } = self.size();
        state.viewers.insert(id, Some(Area { x: 0, y: 0, width, height }));
        id
    }

    pub fn remove_viewer(&self, id: u64) {
        self.lock().viewers.remove(&id);
    }

    pub fn take(&self, id: u64) -> Update {
        let mut state = self.lock();
        let area = state.viewers.get_mut(&id).and_then(Option::take);
        let change = area.map(|area| (area, self.geometry.turn_back(&state.glass, area)));
        Update { is_dark: state.is_dark, change }
    }
}

#[test]
fn each_viewer_sees_what_is_new_for_it() {
    for rotation in 0..4 {
        let shared = Shared::new(Geometry::seen_as(3, 2, rotation));
        let first = shared.add_viewer();
        let everything = Area { x: 0, y: 0, width: 3, height: 2 };
        assert_eq!(shared.take(first).change, Some((everything, vec![0; 6])));
        assert_eq!(shared.take(first).change, None);

        let second = shared.add_viewer();
        shared.show(&[1, 2, 3, 4, 5, 6], Area { x: 1, y: 0, width: 1, height: 1 });
        shared.show(&[1, 2, 3, 4, 5, 6], Area { x: 2, y: 1, width: 1, height: 1 });
        shared.set_dark(true);
        let corner = Area { x: 1, y: 0, width: 2, height: 2 };
        assert_eq!(shared.take(first), Update { is_dark: true, change: Some((corner, vec![2, 0, 0, 6])) });
        assert_eq!(shared.take(second).change, Some((everything, vec![0, 2, 0, 0, 0, 6])));
    }
}
