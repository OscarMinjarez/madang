//! What is read on the screen, in the language of the system or in the chosen one.
mod texts;

use std::sync::atomic::{AtomicU8, Ordering};
use texts::TEXTS;

/// To choose another one, also before anything is opened: en, es or ko.
const VARIABLE: &str = "TOUCH_SHELL_LANG";

/// Position in ALL.
static CURRENT: AtomicU8 = AtomicU8::new(0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Language {
    English,
    Spanish,
    Korean,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::English, Language::Spanish, Language::Korean];

    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Spanish => "es",
            Language::Korean => "ko",
        }
    }

    /// Its name in itself, so that whoever looks for it finds it.
    pub fn name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Spanish => "Español",
            Language::Korean => "한국어",
        }
    }

    /// Also es-MX, or ko_KR.UTF-8.
    pub fn from_code(code: &str) -> Option<Language> {
        Language::ALL.into_iter().find(|language| code.get(..2) == Some(language.code()))
    }
}

pub fn current() -> Language {
    Language::ALL[usize::from(CURRENT.load(Ordering::Relaxed))]
}

/// None: that of the system.
pub fn choose(language: Option<Language>) {
    let language = language.unwrap_or_else(of_system);
    CURRENT.store(language as u8, Ordering::Relaxed);
}

fn of_system() -> Language {
    let chosen = std::env::var(VARIABLE).ok().filter(|name| !name.is_empty());
    let locale = chosen.or_else(sys_locale::get_locale).unwrap_or_default();
    Language::from_code(&locale).unwrap_or(Language::English)
}

/// The text of this key.
pub fn tr(key: &'static str) -> &'static str {
    translate(key, current())
}

/// The text of this key, with its {} filled in order.
pub fn fill(key: &'static str, values: &[&dyn std::fmt::Display]) -> String {
    let mut text = tr(key).to_string();
    for value in values {
        text = text.replacen("{}", &value.to_string(), 1);
    }
    text
}

/// All of them.
#[cfg(all(test, target_os = "linux"))]
pub fn texts() -> &'static [(&'static str, &'static str, &'static str, &'static str)] {
    TEXTS
}

fn translate(key: &'static str, language: Language) -> &'static str {
    let Some((_, english, spanish, korean)) = TEXTS.iter().find(|text| text.0 == key) else {
        return key;
    };
    match language {
        Language::English => english,
        Language::Spanish => spanish,
        Language::Korean => korean,
    }
}

#[test]
fn languages() {
    assert_eq!(Language::from_code("es-MX"), Some(Language::Spanish));
    assert_eq!(Language::from_code("ko_KR.UTF-8"), Some(Language::Korean));
    assert_eq!([Language::from_code("fr-FR"), Language::from_code("")], [None; 2]);
    assert_eq!(translate("exit", Language::Spanish), "Salir");
}

#[test]
fn every_translation_has_the_same_gaps() {
    for (key, english, spanish, korean) in TEXTS {
        let gaps = |text: &str| text.matches("{}").count();
        assert!(gaps(english) == gaps(spanish) && gaps(english) == gaps(korean), "{key}");
    }
}
