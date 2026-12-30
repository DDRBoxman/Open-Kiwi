//! Choices remembered between runs, as `key=value` lines in
//! `~/Library/Application Support/Open Kiwi/settings`. Unknown or damaged lines are ignored.

use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Prefs {
    /// 0–100.
    pub volume: u8,
    pub muted: bool,
    pub absolute_mouse: bool,
    pub mouse_speed: f32,
    /// Width, height and frame rate last picked. `None` leaves the choice to the app.
    pub video: Option<(i32, i32, u32)>,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs { volume: 100, muted: false, absolute_mouse: true, mouse_speed: 1.0, video: None }
    }
}

fn path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join("Library/Application Support/Open Kiwi/settings"))
}

impl Prefs {
    pub fn load() -> Self {
        path().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| Self::parse(&t)).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = path() else { return };
        let dir = path.parent().expect("settings path has a folder");
        if let Err(e) = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&path, self.text())) {
            log::warn!("could not save settings: {e}");
        }
    }

    fn text(&self) -> String {
        let mut t = format!(
            "volume={}\nmuted={}\nabsolute_mouse={}\nmouse_speed={}\n",
            self.volume, self.muted, self.absolute_mouse, self.mouse_speed
        );
        if let Some((w, h, fps)) = self.video {
            t += &format!("video={w}x{h}@{fps}\n");
        }
        t
    }

    fn parse(text: &str) -> Self {
        let mut p = Prefs::default();
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            match key {
                "volume" => p.volume = value.parse().map_or(p.volume, |v: u8| v.min(100)),
                "muted" => p.muted = value.parse().unwrap_or(p.muted),
                "absolute_mouse" => p.absolute_mouse = value.parse().unwrap_or(p.absolute_mouse),
                "mouse_speed" => {
                    p.mouse_speed = value.parse().ok().filter(|s| (0.1..=10.0).contains(s)).unwrap_or(p.mouse_speed)
                }
                "video" => p.video = parse_video(value),
                _ => {}
            }
        }
        p
    }
}

fn parse_video(s: &str) -> Option<(i32, i32, u32)> {
    let (size, fps) = s.split_once('@')?;
    let (w, h) = size.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?, fps.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let p = Prefs { volume: 35, muted: true, absolute_mouse: false, mouse_speed: 1.5, video: Some((1920, 1080, 60)) };
        assert_eq!(Prefs::parse(&p.text()), p);
        assert_eq!(Prefs::parse(&Prefs::default().text()), Prefs::default());
    }

    #[test]
    fn damaged_lines_are_ignored() {
        let p = Prefs::parse("volume=250\nmuted=perhaps\nmouse_speed=0\nvideo=big\nother=1\nnonsense");
        assert_eq!(p, Prefs::default());
        assert_eq!(Prefs::parse("volume=101").volume, 100);
    }
}
