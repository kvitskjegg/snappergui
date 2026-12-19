// Persist only appearance settings, never snapshot selections or permissions.
use std::{env, fs, io, path::{Path, PathBuf}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preferences {
    pub theme: i32,
    pub width: i32,
    pub height: i32,
}

impl Default for Preferences {
    fn default() -> Self {
        Self { theme: 0, width: 1200, height: 720 }
    }
}

impl Preferences {
    pub fn parse(text: &str) -> Self {
        let mut prefs = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let Ok(value) = value.trim().parse::<i32>() else { continue };
            match key.trim() {
                "theme" if (0..=3).contains(&value) => prefs.theme = value,
                "width" if (970..=4096).contains(&value) => prefs.width = value,
                "height" if (610..=2160).contains(&value) => prefs.height = value,
                _ => {}
            }
        }
        prefs
    }

    pub fn load(path: Option<&Path>) -> Self {
        path.and_then(|p| fs::read_to_string(p).ok())
            .map(|text| Self::parse(&text)).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        let text = format!("theme={}\nwidth={}\nheight={}\n",
            self.theme.clamp(0, 3),
            self.width.clamp(970, 4096),
            self.height.clamp(610, 2160));
        fs::write(path, text)
    }
}

pub fn path(demo: bool) -> Option<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(PathBuf::from).filter(|p| p.is_absolute())
            .map(|p| p.join(".config")))?;
    Some(base.join("snappergui").join(if demo { "demo-settings.conf" } else { "settings.conf" }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_roundtrip_parse() {
        assert_eq!(Preferences::parse("theme=3\nwidth=1280\nheight=800\n"),
            Preferences { theme: 3, width: 1280, height: 800 });
    }

    #[test]
    fn preferences_reject_invalid_values() {
        assert_eq!(Preferences::parse("theme=33\nwidth=4\nheight=99999\ninvalid=yes\n"),
            Preferences::default());
    }

    #[test]
    fn preferences_missing_fields_use_defaults() {
        assert_eq!(Preferences::parse("theme = 2\nwidth=bad\n"),
            Preferences { theme: 2, ..Preferences::default() });
    }
}
