use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Off,
    Fade,
    Wipe,
    Curtain,
    Zoom,
    Iris,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Animation {
    pub effect: Effect,
    pub ms: u16,
}
impl Default for Animation {
    fn default() -> Self {
        Self {
            effect: Effect::Fade,
            ms: 240,
        }
    }
}
impl Animation {
    pub fn unless_hidden(self, hidden: bool) -> Self {
        if hidden {
            Self {
                effect: Effect::Off,
                ..self
            }
        } else {
            self
        }
    }
}
pub type Fallible<T> = Result<T, String>;
pub const LIMIT: usize = 32;
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Mask {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub color: String,
    pub opacity: u8,
    pub locked: bool,
    pub image: String,
}
impl Default for Mask {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            width: 360,
            height: 220,
            color: "#000000".into(),
            opacity: 100,
            locked: false,
            image: String::new(),
        }
    }
}
impl Mask {
    pub fn validate(&self) -> Fallible<()> {
        if !(32..=16384).contains(&self.width)
            || !(32..=16384).contains(&self.height)
            || !(10..=100).contains(&self.opacity)
            || self.x.unsigned_abs() > 100000
            || self.y.unsigned_abs() > 100000
        {
            return Err("Use 32–16384 px and 10–100% opacity.".into());
        }
        if self.color.len() != 7
            || !self.color.starts_with('#')
            || !self.color[1..].bytes().all(|v| v.is_ascii_hexdigit())
        {
            return Err("Use a six-digit hex color.".into());
        }
        Ok(())
    }
    pub fn fit(&mut self, (x, y, w, h): (i32, i32, i32, i32)) {
        self.width = self.width.min(w);
        self.height = self.height.min(h);
        self.x = self.x.clamp(x, x + w - self.width);
        self.y = self.y.clamp(y, y + h - self.height);
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Layout {
    pub name: String,
    pub masks: Vec<Mask>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub default: Mask,
    pub animate_masks: Animation,
    pub animate_blackout: Animation,
    pub tutorial_seen: bool,
    pub minimized: bool,
    pub all: bool,
    pub cursor: bool,
    pub minutes: u16,
    pub keys: [String; 6],
    pub blocked: String,
    pub running: bool,
    pub layouts: Vec<Layout>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            default: Mask::default(),
            animate_masks: Animation::default(),
            animate_blackout: Animation::default(),
            tutorial_seen: false,
            minimized: false,
            all: true,
            cursor: true,
            minutes: 0,
            keys: ["O", "F", "E", "L", "S", "H"].map(|k| format!("Ctrl+Alt+Shift+{k}")),
            blocked: String::new(),
            running: false,
            layouts: vec![],
        }
    }
}
pub use crate::shortcuts::shortcut;
impl Settings {
    pub fn matches(&self, exe: &str) -> bool {
        let clean = |s: &str| {
            s.trim()
                .to_ascii_lowercase()
                .trim_end_matches(".exe")
                .to_owned()
        };
        let target = clean(exe);
        !target.is_empty()
            && self
                .blocked
                .split([',', '\n', ';'])
                .any(|p| clean(p) == target)
    }
    pub fn validate(&self) -> Fallible<()> {
        self.default.validate()?;
        for animation in [self.animate_masks, self.animate_blackout] {
            if !(100..=1000).contains(&animation.ms) {
                return Err("Duration must be between 100 and 1000 ms.".into());
            }
        }
        if self.minutes > 1440 || self.layouts.len() > LIMIT {
            return Err("Limit of 32 layouts or 1440 minutes exceeded.".into());
        }
        for layout in &self.layouts {
            if layout.masks.is_empty() || layout.masks.len() > LIMIT {
                return Err("A layout needs 1–32 masks.".into());
            }
            for m in &layout.masks {
                m.validate()?
            }
        }
        let mut unique = std::collections::HashSet::new();
        for k in &self.keys {
            if !unique.insert(shortcut(k)?) {
                return Err("Each shortcut must be unique.".into());
            }
        }
        Ok(())
    }
    pub fn load(path: &Path) -> Fallible<Self> {
        match fs::read(path) {
            Ok(data) => {
                let s: Self = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
                s.validate()?;
                Ok(s)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn save(&self, path: &Path) -> Fallible<()> {
        self.validate()?;
        let tmp = path.with_extension("tmp");
        fs::write(
            &tmp,
            serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?,
        )
        .and_then(|_| fs::rename(tmp, path))
        .map_err(|e| e.to_string())
    }
    pub fn import(&mut self, data: &str) -> Fallible<()> {
        let v: serde_json::Value =
            serde_json::from_str(data.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
        if !v["DefaultWidth"].is_number() {
            return Err("Unrecognized legacy settings.".into());
        }
        self.default = Mask {
            width: v["DefaultWidth"].as_f64().unwrap_or(360.) as i32,
            height: v["DefaultHeight"].as_f64().unwrap_or(220.) as i32,
            opacity: (100. * v["DefaultOpacity"].as_f64().unwrap_or(1.)).round() as u8,
            color: v["DefaultColor"].as_str().unwrap_or("#000000").to_string(),
            image: v["DefaultImagePath"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            locked: v["StartClickThrough"] == true,
            ..Mask::default()
        };
        self.all = v["CoverAllMonitors"] != false;
        self.cursor = v["HideCursorInFullscreen"] != false;
        self.minimized = v["StartMinimized"] == true;
        self.running = v["BlockMode"] == "WhileRunning";
        self.blocked = v["BlockedProcesses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|p| p.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        for (i, name) in [
            "CreateOverlayHotkey",
            "FullscreenHotkey",
            "CloseLastHotkey",
            "ToggleEditHotkey",
            "ShowSettingsHotkey",
        ]
        .iter()
        .enumerate()
        {
            if let Some(key) = v[*name].as_str() {
                self.keys[i] = key.into()
            }
        }
        self.validate()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animation_settings() {
        let mut s: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(s.animate_masks.effect, Effect::Fade);
        s.animate_blackout = Animation {
            effect: Effect::Iris,
            ms: 650,
        };
        let copy: Settings = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        assert_eq!(copy.animate_blackout.effect, Effect::Iris);
        assert_eq!(copy.animate_blackout.ms, 650);
        s.animate_masks.ms = 0;
        assert!(s.validate().is_err());
    }
    #[test]
    fn modifiers() {
        assert_eq!(shortcut(" Shift + ctrl + o "), Ok((6, 79, 0)));
        assert_eq!(shortcut("alt+F12"), Ok((1, 123, 0)))
    }
    #[test]
    fn invalid() {
        for s in ["Ctrl+Ctrl+A", "", "Ctrl+", "Alt+F25", "Ctrl+Unknown"] {
            assert!(shortcut(s).is_err())
        }
    }
    #[test]
    fn duplicate() {
        let mut s = Settings::default();
        s.keys[2] = "Shift+Alt+CTRL+o".into();
        assert!(s.validate().is_err())
    }
    #[test]
    fn filter() {
        let s = Settings {
            blocked: "game.exe, EDITOR ".into(),
            ..Settings::default()
        };
        assert!(s.matches("GAME"));
        assert!(s.matches("editor.exe"));
        assert!(!s.matches("mygame.exe"))
    }
    #[test]
    fn restore() {
        let mut m = Mask {
            x: 2000,
            width: 4000,
            ..Mask::default()
        };
        m.fit((-1920, 0, 1920, 1080));
        assert_eq!((m.x, m.width), (-1920, 1920))
    }
    #[test]
    fn color() {
        for s in ["+000000", "#ffffff0", "#-abcd1", "#💻ab"] {
            assert!(Mask {
                color: s.into(),
                ..Mask::default()
            }
            .validate()
            .is_err())
        }
    }
    #[test]
    fn legacy() {
        let mut s = Settings::default();
        s.import(r#"{"DefaultWidth":512.0,"DefaultOpacity":0.75,"BlockedProcesses":["calc"]}"#)
            .unwrap();
        assert_eq!(s.default.opacity, 75);
        assert!(s.matches("calc.exe"))
    }
    #[test]
    fn roundtrip() {
        let p = std::env::temp_dir().join(format!("matte-{}.json", std::process::id()));
        let mut s = Settings::default();
        s.save(&p).unwrap();
        s.layouts.push(Layout {
            name: "Test".into(),
            masks: vec![Mask::default()],
        });
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p).unwrap().layouts[0].masks[0], s.default);
        fs::remove_file(p).unwrap()
    }
}
