use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lang {
    Uk,
    Ru,
}

impl Default for Lang {
    fn default() -> Self {
        Lang::Uk
    }
}

pub fn detect_installer_lang() -> Lang {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if let Ok(txt) = std::fs::read_to_string(dir.join("lang.txt")) {
                if txt.trim().eq_ignore_ascii_case("ru") {
                    return Lang::Ru;
                }
            }
        }
    }
    Lang::Uk
}

pub fn tr<'a>(lang: Lang, uk: &'a str, ru: &'a str) -> &'a str {
    match lang {
        Lang::Uk => uk,
        Lang::Ru => ru,
    }
}
