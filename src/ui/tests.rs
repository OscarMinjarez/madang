use super::*;
use crate::catalog::App;
use crate::config::Settings;
use crate::device::{Battery, Device, Status};
use crate::event::{queue, Button, Event};
use crate::radio::{Entry, Kind, News, State};
use crate::shell::{Level, Setting};
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::{Event as Input, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::style::Color;
use ratatui::Terminal;

struct Screen {
    shell: Shell,
    terminal: Terminal<TestBackend>,
}

fn app(name: &str) -> App {
    let program = format!("/nonexistent/{name}").into();
    App {
        name: name.into(),
        icon: ">_",
        color: Color::Blue,
        program,
        args: vec![],
        is_full_screen: false,
        is_always_seen: false,
    }
}

impl Screen {
    fn new(width: u16, height: u16) -> Screen {
        let apps = (0..12).map(|i| app(&format!("App {i}"))).collect();
        let area = Rect::new(0, 0, width, height);
        let shell = Shell::new(apps, Settings::default(), area, queue().0, Device::absent());
        Screen { shell, terminal: Terminal::new(TestBackend::new(width, height)).unwrap() }
    }

    fn paint(&mut self) -> String {
        self.shell.settle();
        let shell = &mut self.shell;
        self.terminal
            .draw(|frame| {
                let layers = draw(frame, shell);
                layers.iter().for_each(|layer| layer.merge(frame.buffer_mut()));
            })
            .unwrap();
        self.terminal.backend().to_string()
    }

    fn mouse(&mut self, kind: MouseEventKind, column: u16, row: u16) {
        self.paint();
        let event = MouseEvent { kind, column, row, modifiers: KeyModifiers::NONE };
        self.shell.handle(Event::Input(Input::Mouse(event)));
    }

    fn drag(&mut self, from: (u16, u16), to: (u16, u16)) {
        self.mouse(MouseEventKind::Down(MouseButton::Left), from.0, from.1);
        self.mouse(MouseEventKind::Drag(MouseButton::Left), to.0, to.1);
        self.mouse(MouseEventKind::Up(MouseButton::Left), to.0, to.1);
    }

    fn touch(&mut self, target: Target) {
        self.paint();
        let place = self.shell.targets.place_of(target).unwrap();
        let (column, row) = (place.x + place.width / 2, place.y);
        self.mouse(MouseEventKind::Down(MouseButton::Left), column, row);
        self.mouse(MouseEventKind::Up(MouseButton::Left), column, row);
    }
}

#[test]
fn any_size() {
    for (width, height) in [(1, 1), (5, 3), (20, 8), (40, 70), (120, 30), (300, 100)] {
        let mut screen = Screen::new(width, height);
        let battery = Some(Battery { percent: 31, is_charging: true });
        screen.shell.status = Status { brightness: Some(50), volume: Some(40), battery };
        for target in [Target::Home, Target::Recents, Target::Settings, Target::Panel, Target::Exit] {
            screen.paint();
            screen.shell.activate(target);
        }
    }
}

#[test]
fn the_buttons_are_touched() {
    let mut screen = Screen::new(90, 30);
    screen.mouse(MouseEventKind::Down(MouseButton::Left), 75, 28);
    assert!(screen.shell.is_pressed(Target::Recents) && screen.shell.view() == View::Home);
    screen.mouse(MouseEventKind::Up(MouseButton::Left), 80, 27);
    assert_eq!(screen.shell.view(), View::Recents);

    // released somewhere else, it is a mistake
    screen.mouse(MouseEventKind::Down(MouseButton::Left), 45, 28);
    screen.mouse(MouseEventKind::Up(MouseButton::Left), 5, 28);
    assert_eq!(screen.shell.view(), View::Recents);
}

#[test]
fn what_cannot_be_opened_is_said() {
    let mut screen = Screen::new(90, 30);
    screen.touch(Target::Launch(0));
    assert_eq!(screen.shell.view(), View::Home);
    assert!(screen.shell.notice().is_some_and(|notice| notice.contains("App 0")));
}

#[test]
fn scrolling_with_a_finger() {
    let mut screen = Screen::new(30, 24);
    assert!(!screen.paint().contains("App 11"));
    for _ in 0..20 {
        screen.drag((10, 15), (10, 8));
    }
    assert!(screen.paint().contains("App 11") || screen.paint().contains("Exit"));
    assert!(screen.shell.programs.is_empty() && screen.shell.notice().is_none());
}

#[test]
fn a_list_goes_with_the_finger_and_is_touched_where_it_is_seen() {
    let mut screen = Screen::new(30, 24);
    screen.paint();
    let place = screen.shell.targets.place_of(Target::Launch(2)).unwrap();
    screen.drag((10, 15), (10, 12));
    screen.paint();
    let moved = screen.shell.targets.place_of(Target::Launch(2)).unwrap();
    // it begins to move a little after the finger
    assert!(moved.y < place.y && moved.y >= place.y - 3);
    let main = screen.shell.layout().main;
    assert!(screen.shell.targets.place_of(Target::Launch(0)).is_none_or(|place| main.union(place) == main));
}

#[test]
fn the_panel_is_pulled() {
    let mut screen = Screen::new(60, 30);
    screen.drag((20, 0), (20, 6));
    assert!(screen.shell.is_panel_open);
    screen.drag((20, 6), (20, 2));
    assert!(!screen.shell.is_panel_open);
    screen.touch(Target::Panel);
    assert!(screen.shell.is_panel_open);
    screen.touch(Target::Back);
    assert!(!screen.shell.is_panel_open && screen.shell.view() == View::Home);
}

#[test]
fn sliding_the_brightness() {
    let mut screen = Screen::new(80, 30);
    screen.shell.activate(Target::Settings);
    screen.paint();
    assert!(screen.shell.targets.place_of(Target::Slider(Level::Brightness)).is_none()); // it cannot be changed here
    screen.shell.handle(Event::Device(Status { brightness: Some(50), ..Status::default() }));
    screen.paint();
    let bar = screen.shell.targets.place_of(Target::Slider(Level::Brightness)).unwrap();
    screen.drag((bar.x + bar.width / 2, bar.y), (200, bar.y));
    assert_eq!(screen.shell.status.brightness, Some(100));
    screen.drag((bar.x + 5, bar.y), (0, bar.y));
    assert_eq!(screen.shell.status.brightness, Some(5)); // never dark
}

#[test]
fn the_panel_follows_the_finger() {
    let mut screen = Screen::new(60, 30);
    screen.mouse(MouseEventKind::Down(MouseButton::Left), 20, 0);
    screen.mouse(MouseEventKind::Drag(MouseButton::Left), 20, 5);
    screen.paint();
    let shown = screen.shell.curtains.panel.shown();
    assert!(shown > 0.2 && shown < 0.8 && !screen.shell.is_panel_open);
    // back where it was
    screen.mouse(MouseEventKind::Drag(MouseButton::Left), 20, 0);
    screen.mouse(MouseEventKind::Up(MouseButton::Left), 20, 0);
    screen.paint();
    assert!(!screen.shell.is_panel_open && screen.shell.curtains.panel.shown() == 0.0);
}

fn with_radios(width: u16, height: u16) -> Screen {
    let mut screen = Screen::new(width, height);
    screen.shell.status.volume = Some(40);
    let entry = |i: u8| Entry {
        id: i.to_string(),
        name: format!("Network {i}"),
        signal: Some(90 - i),
        is_secure: i > 0,
        is_known: i < 2,
        is_connected: i == 0,
    };
    let state = State { is_on: true, entries: (0..9).map(entry).collect() };
    for kind in Kind::ALL {
        screen.shell.handle(Event::Radio(kind, News::State(Some(state.clone()))));
    }
    screen
}

#[test]
fn radios_in_any_size() {
    for (width, height) in [(1, 1), (5, 3), (20, 8), (40, 70), (106, 33)] {
        let mut screen = with_radios(width, height);
        let key = screen.shell.radios.entries(Kind::Wifi)[5].key();
        let radio = Target::Change(Setting::Radio(Kind::Wifi));
        for target in [Target::Panel, radio, Target::Entry(Kind::Wifi, key), Target::See, Target::Home] {
            screen.shell.activate(target);
            screen.shell.handle(Event::Button(Button::VolumeUp, true));
            screen.shell.handle(Event::Button(Button::VolumeUp, false));
            screen.paint();
        }
    }
}

#[test]
fn a_network_is_touched() {
    let mut screen = with_radios(106, 33);
    screen.touch(Target::Panel);
    screen.touch(Target::Change(Setting::Radio(Kind::Wifi)));
    assert!(screen.paint().contains("Network 3"));
    let key = screen.shell.radios.entries(Kind::Wifi)[3].key();
    screen.touch(Target::Entry(Kind::Wifi, key));
    screen.touch(Target::Key(crate::keyboard::Key::Letter('z')));
    screen.touch(Target::See);
    let seen = screen.paint();
    assert!(seen.contains("Network 3") && seen.contains(" z▏"));
}

#[test]
fn the_buttons_on_the_side() {
    let mut screen = with_radios(106, 33);
    let mut press = |button| {
        screen.shell.handle(Event::Button(button, true));
        screen.shell.handle(Event::Button(button, false));
        (screen.shell.level(Level::Volume), screen.shell.is_volume_seen(), screen.shell.is_asleep())
    };
    assert_eq!(press(Button::VolumeUp), (Some(45), true, false));
    assert_eq!(press(Button::Power), (Some(45), true, true));
    assert_eq!(press(Button::VolumeDown), (Some(40), true, true));
    assert_eq!(press(Button::Power), (Some(40), true, false));
}
