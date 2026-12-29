//! A copy of what the screen shows, and what each one that looks at it has not seen yet.
use super::Image;
use crate::bare::Area;
use crate::pictures::{Pixel, Size};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

pub struct Shared(Mutex<State>);

struct State {
    image: Image,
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
    /// Where, and its pixels. None if nothing has changed.
    pub change: Option<(Area, Vec<Pixel>)>,
}

impl Shared {
    pub fn new(width: usize, height: usize) -> Shared {
        let image = Image::new(Size { width, height });
        Shared(Mutex::new(State { image, is_dark: false, viewers: HashMap::new(), next_viewer: 0 }))
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn size(&self) -> Size {
        self.lock().image.size
    }

    /// pixels: those of the whole screen, of which only this area has changed.
    pub fn show(&self, pixels: &[Pixel], area: Area) {
        let mut state = self.lock();
        let line = state.image.size.width;
        for y in area.y..area.y + area.height {
            let source = &pixels[y * line + area.x..][..area.width];
            state.image.row_mut(area.x, y, area.width).copy_from_slice(source);
        }
        for change in state.viewers.values_mut() {
            *change = Some(change.map_or(area, |change| change.union(area)));
        }
    }

    pub fn set_dark(&self, is_dark: bool) {
        self.lock().is_dark = is_dark;
    }

    /// For it, everything is new.
    pub fn add_viewer(&self) -> u64 {
        let mut state = self.lock();
        let id = state.next_viewer;
        state.next_viewer += 1;
        let Size { width, height } = state.image.size;
        state.viewers.insert(id, Some(Area { x: 0, y: 0, width, height }));
        id
    }

    pub fn remove_viewer(&self, id: u64) {
        self.lock().viewers.remove(&id);
    }

    pub fn take(&self, id: u64) -> Update {
        let mut state = self.lock();
        let area = state.viewers.get_mut(&id).and_then(Option::take);
        let pixels = |area: Area| {
            let rows = area.y..area.y + area.height;
            rows.flat_map(|y| state.image.row(area.x, y, area.width)).copied().collect()
        };
        Update { is_dark: state.is_dark, change: area.map(|area| (area, pixels(area))) }
    }
}

#[test]
fn each_viewer_sees_what_is_new_for_it() {
    let shared = Shared::new(3, 2);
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
