//! The environment: which programs are open and which one is seen.
mod buttons;
mod curtains;
mod edges;
mod gestures;
mod home;
mod keys;
mod levels;
mod main_loop;
mod navigation;
mod notifications;
mod radios;
mod scroll;
mod settings;
mod sleep;

pub use edges::Edge;
pub use levels::Level;
pub use main_loop::{run_in_terminal, run_on_screen, Host};
pub use navigation::View;
pub use notifications::Notification;
pub use radios::Password;
pub use settings::Setting;

use crate::catalog::App;
use crate::config::Settings;
use crate::device::{Device, Status};
use crate::event::Event;
use crate::keyboard::Keyboard;
use crate::lang::{fill, tr};
use crate::pictures::Gallery;
use crate::program::{Alert, Id, Program};
use crate::radio::Kind;
use crate::ui::{radio_name, Cards, Layout, Target, Targets};
use buttons::Buttons;
use curtains::Curtains;
use edges::Pull;
use gestures::Gesture;
use navigation::Navigation;
use notifications::{Notifications, Source};
use radios::Radios;
use ratatui::crossterm::event::{Event as Input, KeyEventKind};
use ratatui::layout::{Rect, Size};
use scroll::Scroll;
use sleep::Sleep;
use std::collections::HashSet;
use std::fmt::Display;
use std::sync::mpsc::SyncSender;
use std::time::{Duration, Instant};

const NOTICE_TIME: Duration = Duration::from_secs(4);

pub struct Shell {
    pub apps: Vec<App>,
    pub programs: Vec<Program>,
    pub settings: Settings,
    /// The light and the battery.
    pub status: Status,
    pub keyboard: Keyboard,
    pub notifications: Notifications,
    pub radios: Radios,
    buttons: Buttons,
    /// The notifications and the usual settings, over everything else.
    pub is_panel_open: bool,
    /// The card chosen with the keyboard.
    pub selected: usize,
    /// Where the cards are, if they do not fit.
    pub scroll: Scroll,
    /// The exact row of the finger, where it is known.
    finger: Option<f32>,
    /// What can be touched, as it was drawn the last time.
    pub targets: Targets,
    /// What the finger is doing.
    pub gesture: Option<Gesture>,
    /// A finger that comes from an edge, in full screen.
    pull: Option<Pull>,
    pub curtains: Curtains,
    /// There is no terminal around: the letters and the light are ours.
    pub has_own_screen: bool,
    /// The images of the programs, where they can be shown.
    gallery: Option<Gallery>,
    sleep: Sleep,
    navigation: Navigation,
    device: Device,
    /// The keyboard of the screen is then not needed.
    has_real_keys: bool,
    /// A text for a moment, on the upper bar.
    notice: Option<(String, Instant)>,
    /// What does something only if it is touched again, while the notice is there.
    asked: Option<Target>,
    is_over: bool,
    area: Rect,
    next_id: Id,
    events: SyncSender<Event>,
}

impl Shell {
    pub fn new(
        apps: Vec<App>,
        settings: Settings,
        area: Rect,
        events: SyncSender<Event>,
        device: Device,
    ) -> Shell {
        Shell {
            apps,
            programs: vec![],
            settings,
            status: Status::default(),
            keyboard: Keyboard::default(),
            notifications: Notifications::default(),
            radios: Radios::start(&events),
            buttons: Buttons::default(),
            is_panel_open: false,
            selected: 0,
            scroll: Scroll::new(),
            finger: None,
            targets: Targets::default(),
            gesture: None,
            pull: None,
            curtains: Curtains::new(),
            has_own_screen: false,
            gallery: None,
            sleep: Sleep::new(),
            navigation: Navigation::new(),
            device,
            has_real_keys: false,
            notice: None,
            asked: None,
            is_over: false,
            area,
            next_id: 0,
            events,
        }
    }

    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Output(id, bytes) => self.read_program(id, &bytes),
            Event::Device(status) => self.update_status(status),
            Event::Finger(row) => self.move_finger(row),
            Event::Refused => self.say(tr("not allowed").into()),
            Event::Radio(kind, news) => self.hear_radio(kind, news),
            Event::Button(button, is_down) => self.press_button(button, is_down),
            Event::Input(input @ (Input::Key(_) | Input::Mouse(_))) if self.wake_with(&input) => {}
            // Windows also tells when a key is released
            Event::Input(Input::Key(key)) if key.kind != KeyEventKind::Release => self.press_key(&key),
            Event::Input(Input::Mouse(mouse)) => self.touch(mouse),
            Event::Input(Input::Paste(text)) => {
                self.write_password(&text);
                if let Some(program) = self.current_mut() {
                    program.paste(&text);
                }
            }
            Event::Input(Input::Resize(width, height)) => self.resize(Rect::new(0, 0, width, height)),
            Event::Input(_) => {}
        }
        self.fit_programs();
    }

    pub fn view(&self) -> View {
        self.navigation.current()
    }

    pub fn layout(&self) -> Layout {
        Layout::new(self.area, self.is_keyboard_seen(), !self.is_full_screen())
    }

    /// The bars are then hidden, and come from the edges.
    pub fn is_full_screen(&self) -> bool {
        self.current().is_some_and(|program| program.app.is_full_screen)
    }

    /// Only where something can be written.
    pub fn is_keyboard_seen(&self) -> bool {
        self.keyboard.is_open && (self.current().is_some() || self.view() == View::Password)
    }

    pub fn cards(&self) -> Cards {
        Cards::new(self.layout().main, self.view(), self.card_count())
    }

    pub fn notice(&self) -> Option<&str> {
        self.notice.as_ref().map(|(text, _)| text.as_str())
    }

    fn program(&self, id: Id) -> Option<&Program> {
        self.programs.iter().find(|program| program.id == id)
    }

    fn program_mut(&mut self, id: Id) -> Option<&mut Program> {
        self.programs.iter_mut().find(|program| program.id == id)
    }

    /// The one that fills the screen.
    pub fn current(&self) -> Option<&Program> {
        match self.view() {
            View::Program(id) => self.program(id),
            _ => None,
        }
    }

    fn current_mut(&mut self) -> Option<&mut Program> {
        match self.view() {
            View::Program(id) => self.program_mut(id),
            _ => None,
        }
    }

    /// The last one used first.
    pub fn recent(&self) -> impl Iterator<Item = &Program> {
        self.navigation.recent().iter().filter_map(|&id| self.program(id))
    }

    pub fn activate(&mut self, target: Target) {
        match target {
            Target::Back => self.back(),
            Target::Home => self.go(View::Home),
            Target::Recents if self.view() == View::Recents => self.back(),
            Target::Recents => self.go(View::Recents),
            Target::Settings => self.go(View::Settings),
            Target::Launch(i) => self.launch(i),
            Target::Exit => self.exit(),
            Target::Show(id) => self.go(View::Program(id)),
            Target::Close(id) => self.close(id),
            Target::Panel => self.toggle_panel(),
            Target::Outside => self.is_panel_open = false,
            Target::Change(setting) => self.change(setting),
            Target::Turn(power) => self.turn_device(power),
            Target::Switch(kind) => self.switch_radio(kind),
            Target::Entry(kind, key) => self.touch_entry(kind, key),
            Target::Forget(kind, key) => self.forget_entry(kind, key),
            Target::Field => self.keyboard.is_open = true,
            Target::See => self.show_password(),
            Target::Accept => self.accept_password(),
            Target::Notification(id) => self.open_notification(id),
            Target::Dismiss(id) => drop(self.notifications.remove(id)),
            Target::ClearNotifications => self.notifications.clear(),
            // these act as soon as they are touched
            Target::Key(_) | Target::Slider(_) | Target::PanelBody => {}
        }
    }

    /// Returns to it if it was already open.
    fn launch(&mut self, i: usize) {
        let Some(app) = self.apps.get(i) else { return };
        let open = self.recent().find(|program| program.app.is_same(app)).map(|program| program.id);
        match open {
            Some(id) => self.go(View::Program(id)),
            None => self.launch_another(i),
        }
    }

    fn launch_another(&mut self, i: usize) {
        let Some(app) = self.apps.get(i) else { return };
        let size = self.program_size(app.is_full_screen);
        match Program::open(self.next_id, app, size, self.gallery.clone(), self.events.clone()) {
            Ok(program) => {
                self.programs.push(program);
                self.go(View::Program(self.next_id));
                self.next_id += 1;
            }
            Err(error) => {
                let text = fill("could not open", &[&app.name, &error]);
                self.say(text);
            }
        }
    }

    fn close(&mut self, id: Id) {
        self.navigation.forget(id);
        self.programs.retain(|program| program.id != id);
        self.notifications.program_closed(id);
        // there may be fewer cards than before
        self.selected = self.selected.min(self.card_count().saturating_sub(1));
    }

    /// Closing what is open has to be confirmed.
    fn exit(&mut self) {
        let count = self.programs.len();
        self.is_over = count == 0 || self.confirm(Target::Exit, "confirm exit", &count);
    }

    /// The first time it only asks.
    fn confirm(&mut self, target: Target, question: &'static str, about: &dyn Display) -> bool {
        if self.asked.take() == Some(target) {
            self.notice = None;
            return true;
        }
        self.say(fill(question, &[about]));
        self.asked = Some(target);
        false
    }

    fn go(&mut self, view: View) {
        self.navigation.go(view);
        self.arrive();
    }

    /// First what is above everything else.
    fn back(&mut self) {
        if self.is_panel_open {
            self.is_panel_open = false;
        } else if self.is_keyboard_seen() {
            self.keyboard.close();
        } else {
            self.navigation.back();
            self.arrive();
        }
    }

    fn arrive(&mut self) {
        self.selected = 0;
        self.scroll = Scroll::new();
        self.is_panel_open = false;
        // what was being written is not kept
        if self.view() != View::Password && self.radios.password.take().is_some() {
            self.keyboard.close();
        }
        if let View::Program(id) = self.view() {
            self.notifications.remove_from(id);
        }
    }

    fn toggle_panel(&mut self) {
        self.is_panel_open = !self.is_panel_open;
        self.notifications.see_all();
    }

    fn open_notification(&mut self, id: usize) {
        let notification = self.notifications.remove(id);
        if let Some(program) = notification.and_then(|notification| notification.program) {
            self.go(View::Program(program));
        }
    }

    /// Cards of this view, or notifications if the panel is over it.
    pub fn card_count(&self) -> usize {
        match self.view() {
            View::Home | View::Power => self.card_targets().len(),
            View::Recents => self.programs.len(),
            View::Settings => self.setting_rows().len(),
            View::Radio(kind) => self.radios.entries(kind).len() + 1,
            View::Program(_) | View::Password => 0,
        }
    }

    fn read_program(&mut self, id: Id, output: &[u8]) {
        let is_seen = self.view() == View::Program(id);
        let Some(program) = self.program_mut(id) else { return };
        program.process(output);
        let source = Source::from(&*program);
        // whoever is looking at it does not need to be told
        for alert in program.take_alerts().into_iter().filter(|_| !is_seen).take(1) {
            self.notify(
                Source { name: source.name.clone(), ..source },
                match alert {
                    Alert::Bell => tr("wants you").into(),
                    Alert::Text(text) => text,
                },
            );
        }
    }

    fn notify(&mut self, source: Source, text: String) {
        if !self.settings.is_quiet {
            self.say(format!("{} · {text}", source.name));
            self.wake();
        }
        self.notifications.add(source, text);
        if self.is_panel_open {
            self.notifications.see_all();
        }
    }

    fn update_status(&mut self, status: Status) {
        let target = self.gesture.as_ref().and_then(|gesture| gesture.target);
        let is_moving = |level| target == Some(Target::Slider(level));
        // the device answers late, and would fight with the finger
        let keeps_volume = is_moving(Level::Volume) || self.is_volume_seen();
        let keeps_brightness = is_moving(Level::Brightness);
        self.status = Status {
            brightness: if keeps_brightness { self.status.brightness } else { status.brightness },
            volume: if keeps_volume { self.status.volume } else { status.volume },
            ..status
        };
    }

    fn say(&mut self, text: String) {
        self.notice = Some((text, Instant::now() + NOTICE_TIME));
        self.asked = None;
    }

    pub fn resize(&mut self, area: Rect) {
        self.area = area;
        self.fit_programs();
    }

    /// The room for a program does not change by looking at something else.
    fn program_size(&self, is_full_screen: bool) -> Size {
        Layout::new(self.area, self.keyboard.is_open, !is_full_screen).main.as_size()
    }

    fn fit_programs(&mut self) {
        let sizes = [false, true].map(|is_full_screen| self.program_size(is_full_screen));
        self.programs
            .iter_mut()
            .for_each(|program| program.resize(sizes[usize::from(program.app.is_full_screen)]));
    }

    /// Programs that have ended and old notices. True if something has changed.
    pub fn tidy(&mut self) -> bool {
        self.sleep_if_alone();
        self.look_at_radio();
        self.forget_old_images();
        let is_old = self.notice.as_ref().is_some_and(|(_, until)| Instant::now() >= *until);
        if is_old {
            self.notice = None;
            self.asked = None;
        }
        let ended: Vec<_> = self
            .programs
            .iter_mut()
            .filter_map(|program| program.exit_code().map(|code| (program.id, Source::from(&*program), code)))
            .collect();
        let has_ended = !ended.is_empty();
        for (id, source, code) in ended {
            self.program_ended(id, source, code);
        }
        is_old || has_ended
    }

    fn forget_old_images(&mut self) {
        let Some(gallery) = self.gallery.as_ref().filter(|gallery| gallery.is_full()) else { return };
        let mut used = HashSet::new();
        self.programs.iter_mut().for_each(|program| program.add_pieces_in_use(&mut used));
        gallery.keep(&used);
    }

    fn program_ended(&mut self, id: Id, source: Source, code: u32) {
        let is_seen = self.view() == View::Program(id);
        self.close(id);
        let text = match code {
            0 => fill("ended", &[&source.name]),
            _ => fill("ended badly", &[&source.name, &code]),
        };
        if is_seen {
            self.say(text);
        } else {
            self.notify(Source { program: None, ..source }, text);
        }
    }

    /// What is written on the upper bar.
    pub fn title(&self) -> String {
        match (self.view(), self.current()) {
            (View::Recents, _) => tr("recents").into(),
            (View::Settings, _) => tr("settings").into(),
            (View::Radio(kind), _) => radio_name(kind).into(),
            (View::Password, _) => radio_name(Kind::Wifi).into(),
            (View::Power, _) => tr("power").into(),
            (_, Some(program)) if !program.title().is_empty() => {
                format!("{} · {}", program.app.name, program.title())
            }
            (_, Some(program)) => program.app.name.clone(),
            _ => tr("home").into(),
        }
    }
}

impl From<&Program> for Source {
    fn from(program: &Program) -> Source {
        let App { name, icon, color, .. } = &program.app;
        Source { program: Some(program.id), name: name.clone(), icon, color: *color }
    }
}
