//! The few choices that outlive a launch. A missing or damaged file simply
//! starts the tutorial again, with the sound on.
use crate::{gpu::Gpu, strings::APP_ID};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

pub const FRAME_RATES: [u16; 6] = [20, 24, 30, 40, 60, 120];
const DEFAULT_FPS: u16 = 120;
const DEFAULT_SIZE: u16 = 100;
pub const SIZES: [u16; 4] = [50, DEFAULT_SIZE, 150, 200];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    pub sound: bool,
    pub tutorial_done: bool,
    pub fps: u16,
    pub size_percent: u16,
    /// The card she is drawn on, or `None` to leave it to the system.
    pub gpu: Option<Gpu>,
    santa_off_year: Option<i32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            tutorial_done: false,
            fps: DEFAULT_FPS,
            size_percent: DEFAULT_SIZE,
            gpu: None,
            santa_off_year: None,
        }
    }
}

pub(crate) fn directory() -> Option<PathBuf> {
    let var = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    let folder = if cfg!(target_os = "macos") {
        var("HOME")?.join("Library/Application Support")
    } else if cfg!(windows) {
        var("APPDATA")?
    } else {
        var("XDG_CONFIG_HOME").or_else(|| Some(var("HOME")?.join(".config")))?
    };
    Some(folder.join(APP_ID))
}

fn path() -> Option<PathBuf> {
    Some(directory()?.join("settings.json"))
}

impl Settings {
    pub fn frame_period(self) -> std::time::Duration {
        std::time::Duration::from_secs_f64(1. / f64::from(self.fps))
    }

    pub fn zoom(self) -> f32 {
        f32::from(self.size_percent) / 100.
    }

    pub fn next_size(self) -> u16 {
        SIZES
            .into_iter()
            .find(|&size| size > self.size_percent)
            .unwrap_or(SIZES[0])
    }

    // None hides the menu item. An unchecked item stays available all day.
    pub fn santa_for(&self, christmas: Option<i32>) -> Option<bool> {
        christmas.map(|year| self.santa_off_year != Some(year))
    }

    pub fn toggle_santa(&mut self, year: i32) {
        self.santa_off_year = (self.santa_off_year != Some(year)).then_some(year);
    }

    fn parse(text: &str) -> (Self, Option<String>) {
        let value: Value = serde_json::from_str(text).unwrap_or_default();
        let default = Self::default();
        let get = |key: &str, or| value[key].as_bool().unwrap_or(or);
        let settings = Self {
            sound: get("sound", default.sound),
            tutorial_done: get("tutorial_done", default.tutorial_done),
            santa_off_year: value["santa_off_year"]
                .as_i64()
                .and_then(|year| i32::try_from(year).ok()),
            fps: value["fps"]
                .as_u64()
                .and_then(|n| u16::try_from(n).ok())
                .filter(|n| FRAME_RATES.contains(n))
                .unwrap_or(DEFAULT_FPS),
            size_percent: value["size_percent"]
                .as_u64()
                .and_then(|size| u16::try_from(size).ok())
                .filter(|size| SIZES.contains(size))
                .unwrap_or(DEFAULT_SIZE),
            gpu: value["gpu"].as_str().and_then(|gpu| gpu.parse().ok()),
        };
        (settings, value["display"].as_str().map(String::from))
    }

    fn text(&self, display: Option<&str>) -> String {
        format!(
            "{:#}\n",
            json!({
                "sound": self.sound,
                "tutorial_done": self.tutorial_done,
                "fps": self.fps,
                "size_percent": self.size_percent,
                "gpu": self.gpu.map(|gpu| gpu.to_string()),
                "display": display,
                "santa_off_year": self.santa_off_year,
            })
        )
    }

    pub fn load() -> (Self, Option<String>) {
        path()
            .and_then(|p| fs::read_to_string(p).ok())
            .map_or_else(Default::default, |text| Self::parse(&text))
    }

    // Losing a preference must never interrupt play. Replace the file in one
    // step, so a crash cannot leave half of it behind.
    pub fn save(&self, display: Option<&str>) {
        let Some(path) = path() else { return };
        let write = || {
            fs::create_dir_all(path.parent().unwrap())?;
            let draft = path.with_extension("json.tmp");
            fs::write(&draft, self.text(display))?;
            fs::rename(draft, &path)
        };
        if let Err(e) = write() {
            eprintln!("Could not save {}: {e}", path.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_survive_a_round_trip_and_bad_files_fall_back() {
        let s = Settings {
            sound: false,
            tutorial_done: true,
            fps: 30,
            size_percent: 150,
            gpu: "10de:2c02".parse().ok(),
            santa_off_year: Some(2026),
        };
        assert_eq!(
            Settings::parse(&s.text(Some("DP-2"))),
            (s, Some("DP-2".into()))
        );
        for text in [
            "",
            "{",
            "[]",
            r#"{"sound": 3}"#,
            r#"{"display": 3}"#,
            r#"{"gpu": "?"}"#,
        ] {
            assert_eq!(Settings::parse(text), (Settings::default(), None));
        }
    }

    #[test]
    fn frame_rates_are_safe_and_evenly_paced() {
        for fps in FRAME_RATES {
            let prefs = Settings {
                fps,
                ..Settings::default()
            };
            assert_eq!(Settings::parse(&prefs.text(None)).0, prefs);
            assert!((prefs.frame_period().as_secs_f64() * f64::from(fps) - 1.).abs() < 1e-6);
        }
        for n in [0, 17, 121, 65556] {
            assert_eq!(
                Settings::parse(&format!(r#"{{"fps":{n}}}"#)).0.fps,
                DEFAULT_FPS
            );
        }
    }

    #[test]
    fn santa_can_be_switched_back_on_and_resets_next_christmas() {
        let (mut prefs, _) = Settings::parse(r#"{"sound":false}"#);
        assert_eq!(prefs.santa_for(None), None);
        assert_eq!(prefs.santa_for(Some(2026)), Some(true));
        prefs.toggle_santa(2026);
        let (mut reopened, _) = Settings::parse(&prefs.text(None));
        assert_eq!(reopened.santa_for(Some(2026)), Some(false));
        assert_eq!(reopened.santa_for(None), None);
        assert_eq!(reopened.santa_for(Some(2027)), Some(true));
        reopened.toggle_santa(2026);
        let (enabled, _) = Settings::parse(&reopened.text(None));
        assert_eq!(enabled.santa_for(Some(2026)), Some(true));
        assert!(!enabled.sound);
    }

    #[test]
    fn size_shortcut_cycles_through_the_four_tray_choices() {
        let mut settings = Settings::default();
        for percent in [150, 200, 50, 100] {
            settings.size_percent = settings.next_size();
            assert_eq!(settings.size_percent, percent);
        }
    }

    #[test]
    fn old_settings_and_invalid_sizes_keep_the_original_scale() {
        let (original, display) = Settings::parse(r#"{"sound":false,"tutorial_done":true}"#);
        assert!(!original.sound && original.tutorial_done);
        assert_eq!(original.zoom(), 1.);
        assert_eq!(display, None);
        for size in ["-10", "49", "135", "201", "65636", "null", "1.2", r#""90""#] {
            let text = format!(r#"{{"sound":false,"tutorial_done":true,"size_percent":{size}}}"#);
            assert_eq!(Settings::parse(&text), (original, None));
        }
        for size_percent in SIZES {
            let settings = Settings {
                size_percent,
                ..original
            };
            assert_eq!(Settings::parse(&settings.text(None)), (settings, None));
        }
    }
}
