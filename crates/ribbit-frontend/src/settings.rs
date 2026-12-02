//! User settings, kept in `settings.toml` in the app's data folder
//! (Windows: %APPDATA%\Ribbit; Android: the app's private storage).

use crate::gpu::Display;
use ribbit_input::Button;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use winit::keyboard::KeyCode;

pub const MAX_RECENT: usize = 8;

fn default_didj_hd() -> u32 {
    1
}

fn default_didj_cpu_scale() -> u32 {
    2
}

fn default_true() -> bool {
    true
}

/// A user-made folder grouping library games.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct LibraryFolder {
    pub name: String,
    pub games: Vec<PathBuf>,
}

/// Screen recording encoder preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum RecordEncoder {
    /// H.264 video + AAC audio (.mp4). Widely compatible, small files.
    #[default]
    H264,
    /// H.265 video + AAC audio (.mp4). Smaller files, slower to encode.
    H265,
    /// VP9 video + Opus audio (.webm). Open formats.
    Vp9,
    /// FFV1 video + raw PCM audio (.mkv). Lossless, large files.
    Lossless,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// System firmware dumped from your own Leapster.
    pub bios: Option<PathBuf>,
    /// Cartridges opened recently, newest first.
    pub recent_carts: Vec<PathBuf>,
    /// Folders the game library scans for cartridges.
    pub rom_folders: Vec<PathBuf>,
    /// Zippity dumps whose saved players the user chose to keep (not asked
    /// about again).
    pub zippity_keep_saves: Vec<PathBuf>,
    /// The Zippity player stands on the mat's home spot (both footprints
    /// held) unless they choose otherwise: Mickey Says and others wait for
    /// it. Shift toggles it while a Zippity runs.
    pub zippity_on_home: bool,
    pub display: Display,
    /// AI upscaler style, quality and resolution (Display::Ai).
    pub ai: crate::upscale::AiSettings,
    /// Window size as a multiple of 160 pixels (0 = the largest that fits
    /// the screen).
    pub window_scale: u32,
    /// The picture turned this many quarters clockwise (0-3), the stylus
    /// with it (LeapPad e-books drawn sideways): every console but the
    /// Leapster models, whose square LCD goes through its own display and
    /// HD drawing. At once.
    pub screen_rotation: u8,
    pub volume: f32,
    /// Host-side sound effects (the hardware is mono, 8 kHz).
    pub audio_enhance: crate::audio_out::Enhance,
    /// Leapster 2 PCM sound: 32 kHz as the hardware plays it, or 8 kHz.
    pub pcm_rate: crate::audio_out::PcmRate,
    /// Leapster 2 PCM sound at 32 kHz: low-passed (clean) or as emulated.
    pub pcm_clean: crate::audio_out::PcmClean,
    pub muted: bool,
    /// Emulation speed in percent (0 = unlimited).
    pub speed_percent: u32,
    /// Button name -> key name (winit `KeyCode` names, e.g. "ArrowUp").
    pub keys: BTreeMap<String, String>,
    /// EXPERIMENTAL, UNVERIFIED MAME-derived touchscreen model.
    pub experimental_touch: bool,
    /// Boot with straps bit 14 set (MAME's default), so the BIOS uses the
    /// saved calibration instead of forcing calibration at every boot.
    /// Ribbit's machine default (a Leapster 2 measurement) has it clear.
    pub skip_boot_calibration: bool,
    /// Leapster 2: start a cartridge directly instead of through the
    /// system's start-up screens and main menu (as a real one does).
    pub leapster2_skip_menu: bool,
    /// Leapster 2: the CPU's caches hold data as on the console, so `.di`
    /// accesses, DMA and the LCD can see RAM differ from the cache (catches
    /// homebrew that works only with coherent memory). Off: faster, coherent.
    pub leapster2_cache_contents: bool,
    /// Press the calibration targets automatically (needs the touchscreen).
    pub auto_calibrate: bool,
    /// Show the game being played on Discord.
    pub discord_presence: bool,
    /// CPU clock in MHz: 96 is the nominal figure, 48 is what MAME runs.
    pub cpu_mhz: u64,
    /// EXPERIMENTAL: MAME's workaround of reading every unresolved GPIO line
    /// as 1 ("to avoid detecting a shutdown for now"), which the v1.5 BIOS
    /// needs to stay on. A guess, not hardware behaviour.
    pub mame_gpio_lines: bool,
    /// Where saves go (default: `saves` in the data folder).
    pub save_dir: Option<PathBuf>,
    pub show_status_bar: bool,
    /// F3: the details panel (frame rates, speed, sound, GPU) over the game.
    #[serde(default)]
    pub show_details: bool,
    /// EXPERIMENTAL: redraw the BIOS's Flash vector art at 4x (640x640)
    /// instead of showing the 160x160 LCD (ribbit_core::hd).
    pub hd_vectors: bool,
    /// With HD vectors: art that has no vector original (bitmaps in the
    /// Flash movies, games drawn by their own code) traced into smooth
    /// shapes (ribbit_core::pixelart). Off by default: the original pixels.
    pub hd_trace_pixel_art: bool,
    /// Let the Leapster turn itself off when nothing is pressed for a while
    /// (as the real console does); Ribbit then closes the game. Off by
    /// default: Ribbit keeps it on.
    pub turn_off_when_idle: bool,
    /// With `turn_off_when_idle`: flash the taskbar button in the last
    /// minute before the power-off. (On Windows this also raises an
    /// auto-hidden taskbar until Ribbit is clicked, hence the choice.)
    pub flash_before_idle_off: bool,
    /// Pause the game while Ribbit's window is not the active one.
    pub pause_in_background: bool,
    /// The console Leapster games play on from the library ("Leapster",
    /// "Leapster TV", ...; empty: the original Leapster).
    pub library_console: String,
    /// The library page open last ("Leapster", "Zippity", ...; empty: all
    /// games; "Books": all books), where the library opens next time.
    pub library_tab: String,
    /// Console view for the Leapster handhelds (Leapster, L-MAX, Leapster
    /// 2): the screen inside a drawing of the handheld, with clickable
    /// controls (see `console_view`). Off by default, Ribbit's usual plain
    /// screen.
    pub console_view: bool,
    /// Console view for the RockIt Twist: on by default (its controls are
    /// what its research preview is for).
    pub console_view_twist: bool,
    /// Console view: show each control's keyboard key on it, as a keycap
    /// that lights up when pressed.
    pub console_view_keys: bool,
    /// EXPERIMENTAL: on an L-MAX, drive the TV video chip, so both its
    /// pictures show (TV and handheld LCD, arranged by `lmax_layout`).
    /// None: automatic (on for the v2.2 BaseROM, which drives both screens;
    /// off for v2.1, whose LCD blanks). Some(true/false): forced on/off.
    #[serde(default)]
    pub lmax_tv_output: Option<bool>,
    /// How the L-MAX's TV picture and LCD share the screen (F6 steps;
    /// two_screens.rs).
    pub lmax_layout: crate::two_screens::Layout,
    /// The L-MAX's TV and LCD change places (side by side, stacked, and
    /// which goes on the second window or display) (Shift+F6).
    pub lmax_swap: bool,
    /// Separate windows (desktop): the monitor the TV window opens on, by
    /// name (None: beside the main window, as when that monitor is gone).
    pub lmax_tv_monitor: Option<String>,
    /// The TV window opens full screen on that monitor (only when one is
    /// chosen and connected; off unless chosen).
    pub lmax_tv_fullscreen: bool,
    /// A folder written onto the RockIt Twist's internal storage at power-on
    /// (laid out like its F: drive), if one is chosen.
    pub twist_content: Option<PathBuf>,
    /// The Leapster 2's SD card folder, if one is chosen: the card is made
    /// from it at power-on and what the console writes goes back into it.
    pub leapster2_sd_folder: Option<PathBuf>,
    /// Offer the RockIt Twist on the PC's USB (a USB/IP server for
    /// usbip-win2 and LeapFrog Connect).
    pub twist_usb: bool,
    /// Offer a running Leapster 2 on the PC's USB (USB/IP, as `twist_usb`).
    pub leapster2_usb: bool,
    /// Offer the Didj on the PC's USB (USB/IP, as `twist_usb`).
    pub didj_usb: bool,
    /// The Leapster Explorer offered on this PC's USB (USB/IP), as `didj_usb`.
    pub explorer_usb: bool,
    /// Offer the Didj's serial console to terminals on this PC (TCP port
    /// `serial::PORT`, 127.0.0.1 only).
    pub didj_serial_tcp: bool,
    /// Say when a Didj starts without packages it can do without
    /// (`ribbit_didj::package::EXTRAS`: JetPack Heroes, an avatar).
    pub didj_extras_notice: bool,
    /// The player's RockIt Twist keys: action (`twist::action_name`) to key
    /// name; actions not here keep their default keys.
    pub twist_keys: BTreeMap<String, String>,
    /// The player's Zippity keys: action (`zippity::action_name`) to key
    /// name; actions not here keep their default keys (`zippity::KEYS`).
    pub zippity_keys: BTreeMap<String, String>,
    /// The original LeapPad's base ROM (kept apart from the Leapster's BIOS).
    pub leappad_bios: Option<PathBuf>,
    /// The base ROMs of the other LeapPad models (My First LeapPad, Little
    /// Touch LeapPad, LeapPad Plus Microphone), by `Model::name`.
    #[serde(default)]
    pub leappad_bases: BTreeMap<String, PathBuf>,
    /// The virtual book opened last with each LeapPad cartridge (cartridge
    /// file -> book file; "" is the pad with no cartridge).
    pub leappad_books: BTreeMap<String, PathBuf>,
    /// LeapPad: show the book alone, larger, instead of on the drawn pad.
    pub leappad_book_only: bool,
    /// LeapPad: the debug panel (the firmware's log, pen and touch reports).
    pub leappad_debug: bool,
    /// LeapPad: play LeapPad Classic cartridges, which the ILA2 base ROM's
    /// own list refuses (off: as that base does).
    pub leappad_classic: bool,
    /// LeapPad: the pen touches GO by itself on the first page once the pad
    /// has started, and on each page turned to with the arrows.
    pub leappad_auto_go: bool,
    /// My First LeapPad: its ABC Phonics Bus template lies on the pad.
    pub leappad_template: bool,
    /// LeapPad: show the books' words, transcribed on this PC.
    pub leappad_words: bool,
    /// Ask GitHub for a newer release when Ribbit starts.
    pub check_for_updates: bool,
    /// The BIOS picked in the library for each console other than the
    /// original Leapster (console name -> file; the Leapster's is `bios`).
    pub bios_picked: BTreeMap<String, PathBuf>,
    /// The Ribbit version that ran last: a different one backs the saves up
    /// first (`backup::before_update`).
    pub last_version: String,
    /// On-screen touch controls: shown when the screen is touched (from
    /// the start on Android), hidden again by any key or controller button.
    pub touch_controls: bool,
    /// Android: show a small menu button in the top-left corner during games
    /// instead of swiping from the left edge to open the side menu.
    #[serde(default)]
    pub touch_menu_button: bool,
    /// A release the player chose to skip ("v1.2.0"): not announced at
    /// start-up again (Help → Check for updates still shows it).
    pub skipped_update: String,
    /// Android: the quick start's first page (the AI note) was read.
    pub ai_notice_seen: bool,
    /// Every BIOS opened with File > Open BIOS, newest first: the library
    /// keeps listing them all, not just the last one (`bios`).
    pub opened_bios: Vec<PathBuf>,
    /// Enable the JIT (ARCompact → x86-64 compiled blocks). Applies at the
    /// next start; disable if a game misbehaves only with the JIT on.
    #[serde(default = "default_true")]
    pub jit_enabled: bool,
    /// Screen recording: encoder preset.
    pub record_encoder: RecordEncoder,
    /// Screen recording: output folder (None = recordings/ in data dir).
    pub record_folder: Option<PathBuf>,
    /// Play the console's shutdown animation when closing a game back to the
    /// library (save is always done first; skipped if a save state was loaded).
    #[serde(default = "default_true")]
    pub close_with_shutdown: bool,
    /// Didj: Enhanced mode, the firmware's own faults fixed
    /// (`ribbit_didj::enhanced`); off: Original, as LeapFrog shipped it.
    /// From the next power-on.
    #[serde(default = "default_true")]
    pub didj_enhanced: bool,
    /// Didj, Enhanced mode: the processor at this many times its 393 MHz
    /// (1 = original). From the next power-on.
    #[serde(default = "default_didj_cpu_scale")]
    pub didj_cpu_scale: u32,
    /// Didj, with `didj_enhanced`: Enhanced (new), the programs run without
    /// the Didj's kernel (`ribbit_didj::hle`; experimental). From the next
    /// power-on.
    #[serde(default)]
    pub didj_hle: bool,
    /// Leapster Explorer: Enhanced (new), its programs without its kernel
    /// (`ribbit_didj::hle::explorer`; experimental). From the next power-on.
    #[serde(default)]
    pub explorer_hle: bool,
    /// LeapPad Explorer: its screen shown upright, as its menus are drawn
    /// (turned a quarter from the panel; `didj::rotate_upright`). Off: as
    /// the panel, as its own games and the keyboard draw. At once.
    #[serde(default = "default_true")]
    pub leappad_upright: bool,
    /// Didj, Enhanced (new): in-between frames, smooth motion whatever the
    /// game's frame rate. At once.
    #[serde(default = "default_true")]
    pub didj_smooth: bool,
    /// Didj: skip drawing frames while the PC can't keep up (the game runs
    /// the same; the picture updates less often). Off: every frame drawn.
    #[serde(default)]
    pub didj_frame_skip: bool,
    /// Didj: HD drawing, the 3D engine at this many times the resolution
    /// with its textures upscaled (1 off; experimental).
    #[serde(default = "default_didj_hd")]
    pub didj_hd: u32,
    /// Didj: the 3D engine dithers where games ask for it, as the real one
    /// does (off: colours rounded, smoother). At once.
    #[serde(default)]
    pub didj_dither: bool,
    /// Didj: the system package (DIDJ-0x000E0003….lfp) last started, for a
    /// cartridge opened from a folder that doesn't hold the firmware.
    #[serde(default)]
    pub didj_package: Option<PathBuf>,
    /// Favorited games (paths), in the order they were starred.
    pub favorites: Vec<PathBuf>,
    /// Tabs where "Internal" (built-in) games are hidden; key is the tab name
    /// ("all", "Leapster", "Leapster 2", …).
    pub hide_builtin_tabs: BTreeSet<String>,
    /// User-made folders grouping library games.
    pub folders: Vec<LibraryFolder>,
    /// Games' own settings (game_settings.rs), by cartridge file name: only
    /// those that differ from the usual ones.
    pub game_settings: BTreeMap<String, toml::Table>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            bios: None,
            recent_carts: Vec::new(),
            rom_folders: Vec::new(),
            zippity_keep_saves: Vec::new(),
            zippity_on_home: false,
            display: Display::Pixel,
            ai: Default::default(),
            window_scale: 0,
            screen_rotation: 0,
            volume: 0.8,
            audio_enhance: Default::default(),
            pcm_rate: Default::default(),
            pcm_clean: Default::default(),
            muted: false,
            speed_percent: 100,
            keys: default_keys(),
            experimental_touch: true,
            skip_boot_calibration: false,
            leapster2_skip_menu: false,
            leapster2_cache_contents: true,
            auto_calibrate: true,
            discord_presence: true,
            cpu_mhz: 96,
            mame_gpio_lines: false,
            save_dir: None,
            show_status_bar: true,
            show_details: false,
            hd_vectors: false,
            hd_trace_pixel_art: false,
            turn_off_when_idle: false,
            flash_before_idle_off: true,
            pause_in_background: true,
            library_console: String::new(),
            library_tab: String::new(),
            console_view: false,
            console_view_twist: true,
            console_view_keys: true,
            lmax_tv_output: None,
            // Android: the TV on the main display and the LCD on a second one
            // (a dual-screen handheld), else stacked in the one.
            lmax_layout: if cfg!(target_os = "android") {
                crate::two_screens::Layout::Separate
            } else {
                crate::two_screens::Layout::Stacked
            },
            lmax_swap: false,
            lmax_tv_monitor: None,
            lmax_tv_fullscreen: false,
            twist_content: None,
            leapster2_sd_folder: None,
            twist_usb: false,
            leapster2_usb: false,
            didj_usb: false,
            explorer_usb: false,
            didj_serial_tcp: false,
            didj_extras_notice: true,
            twist_keys: BTreeMap::new(),
            zippity_keys: BTreeMap::new(),
            leappad_bios: None,
            leappad_bases: BTreeMap::new(),
            leappad_books: BTreeMap::new(),
            leappad_book_only: false,
            leappad_debug: false,
            leappad_classic: true,
            leappad_auto_go: true,
            leappad_template: false,
            leappad_words: true,
            check_for_updates: true,
            bios_picked: BTreeMap::new(),
            last_version: String::new(),
            touch_controls: true,
            touch_menu_button: false,
            skipped_update: String::new(),
            ai_notice_seen: false,
            opened_bios: Vec::new(),
            jit_enabled: true,
            record_encoder: RecordEncoder::H264,
            record_folder: None,
            close_with_shutdown: false,
            didj_enhanced: true,
            didj_hle: false,
            explorer_hle: false,
            leappad_upright: true,
            didj_smooth: true,
            didj_dither: false,
            didj_cpu_scale: default_didj_cpu_scale(),
            didj_frame_skip: false,
            didj_hd: default_didj_hd(),
            didj_package: None,
            favorites: Vec::new(),
            hide_builtin_tabs: BTreeSet::new(),
            folders: Vec::new(),
            game_settings: BTreeMap::new(),
        }
    }
}

pub fn button_name(b: Button) -> String {
    format!("{b:?}")
}

/// Buttons shown in the bindings dialog, in Leapster order.
pub const BINDABLE: [Button; 12] = [
    Button::Up,
    Button::Down,
    Button::Left,
    Button::Right,
    Button::A,
    Button::B,
    Button::Hint,
    Button::Home,
    Button::Pause,
    Button::VolumeUp,
    Button::VolumeDown,
    Button::Contrast,
];

pub fn default_keys() -> BTreeMap<String, String> {
    [
        (Button::Up, "ArrowUp"),
        (Button::Down, "ArrowDown"),
        (Button::Left, "ArrowLeft"),
        (Button::Right, "ArrowRight"),
        (Button::A, "KeyZ"),
        (Button::B, "KeyX"),
        (Button::Hint, "KeyH"),
        (Button::Home, "Backspace"),
        (Button::Pause, "Enter"),
        (Button::VolumeUp, "Equal"),
        (Button::VolumeDown, "Minus"),
    ]
    .into_iter()
    .map(|(b, k)| (button_name(b), k.to_string()))
    .collect()
}

/// A key's name as short as a keycap shows it ("ArrowUp" -> "↑",
/// "Numpad7" -> "7", "PageUp" -> "PgUp").
pub fn cap_text(name: &str) -> String {
    match name {
        "ArrowUp" => "↑".into(),
        "ArrowDown" => "↓".into(),
        "ArrowLeft" => "←".into(),
        "ArrowRight" => "→".into(),
        "NumpadMultiply" => "*".into(),
        "NumpadSubtract" | "Minus" => "-".into(),
        "Equal" => "=".into(),
        "PageUp" => "PgUp".into(),
        "PageDown" => "PgDn".into(),
        "Backspace" => "Bksp".into(),
        "ShiftLeft" | "ShiftRight" => "Shift".into(),
        "ControlLeft" => "Ctrl".into(),
        "AltLeft" => "Alt".into(),
        "NumpadEnter" => "Enter".into(),
        "Semicolon" => ";".into(),
        "Quote" => "'".into(),
        "Comma" => ",".into(),
        "Period" => ".".into(),
        "Slash" => "/".into(),
        "BracketLeft" => "[".into(),
        "BracketRight" => "]".into(),
        n => n.strip_prefix("Numpad").map(str::to_string).unwrap_or_else(|| key_label(n)),
    }
}

/// Keys that can be bound, by name.
const KEYS: &[KeyCode] = &[
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::Enter,
    KeyCode::Space,
    KeyCode::Backspace,
    KeyCode::Tab,
    KeyCode::ShiftLeft,
    KeyCode::ShiftRight,
    KeyCode::ControlLeft,
    KeyCode::AltLeft,
    KeyCode::Minus,
    KeyCode::Equal,
    KeyCode::Comma,
    KeyCode::Period,
    KeyCode::Slash,
    KeyCode::Semicolon,
    KeyCode::Quote,
    KeyCode::BracketLeft,
    KeyCode::BracketRight,
    KeyCode::Numpad0,
    KeyCode::Numpad1,
    KeyCode::Numpad2,
    KeyCode::Numpad3,
    KeyCode::Numpad4,
    KeyCode::Numpad5,
    KeyCode::Numpad6,
    KeyCode::Numpad7,
    KeyCode::Numpad8,
    KeyCode::Numpad9,
    KeyCode::KeyA,
    KeyCode::KeyB,
    KeyCode::KeyC,
    KeyCode::KeyD,
    KeyCode::KeyE,
    KeyCode::KeyF,
    KeyCode::KeyG,
    KeyCode::KeyH,
    KeyCode::KeyI,
    KeyCode::KeyJ,
    KeyCode::KeyK,
    KeyCode::KeyL,
    KeyCode::KeyM,
    KeyCode::KeyN,
    KeyCode::KeyO,
    KeyCode::KeyP,
    KeyCode::KeyQ,
    KeyCode::KeyR,
    KeyCode::KeyS,
    KeyCode::KeyT,
    KeyCode::KeyU,
    KeyCode::KeyV,
    KeyCode::KeyW,
    KeyCode::KeyX,
    KeyCode::KeyY,
    KeyCode::KeyZ,
    KeyCode::Digit0,
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

pub fn key_name(k: KeyCode) -> String {
    format!("{k:?}")
}

pub fn key_from_name(name: &str) -> Option<KeyCode> {
    KEYS.iter().copied().find(|k| key_name(*k) == name)
}

/// A friendlier label for menus ("ArrowUp" -> "Up", "KeyZ" -> "Z").
pub fn key_label(name: &str) -> String {
    name.strip_prefix("Key")
        .or_else(|| name.strip_prefix("Digit"))
        .or_else(|| name.strip_prefix("Arrow"))
        .unwrap_or(name)
        .to_string()
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).unwrap_or_else(|e| {
                // Kept aside, not written over (e.g. settings from a newer
                // Ribbit read by an older one).
                tracing::warn!(target: "ribbit::settings", "ignoring unreadable {}: {e}", path.display());
                crate::backup::set_aside(path, "unreadable");
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, toml::to_string_pretty(self)?)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    /// The button a key is bound to, if any.
    pub fn button_for(&self, key: KeyCode) -> Option<Button> {
        let name = key_name(key);
        self.keys
            .iter()
            .find(|(_, k)| **k == name)
            .and_then(|(b, _)| BINDABLE.into_iter().find(|x| button_name(*x) == *b))
    }

    pub fn key_for(&self, b: Button) -> Option<&str> {
        self.keys.get(&button_name(b)).map(String::as_str)
    }

    pub fn bind(&mut self, b: Button, key: KeyCode) {
        let name = key_name(key);
        self.keys.retain(|_, k| *k != name); // one button per key
        self.keys.insert(button_name(b), name);
    }

    pub fn add_recent(&mut self, cart: &Path) {
        self.recent_carts.retain(|p| p != cart);
        self.recent_carts.insert(0, cart.to_path_buf());
        self.recent_carts.truncate(MAX_RECENT);
    }
}

/// The app's data folder (settings, saves, screenshots).
pub fn default_data_dir() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("Ribbit");
    }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(xdg).join("ribbit");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".config").join("ribbit");
    }
    PathBuf::from("ribbit-data")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_round_trip_and_bindings_are_unique() {
        let s = Settings::default();
        let text = toml::to_string_pretty(&s).unwrap();
        assert_eq!(toml::from_str::<Settings>(&text).unwrap(), s);
        assert_eq!(s.button_for(KeyCode::KeyZ), Some(Button::A));
        let mut s = s;
        s.bind(Button::B, KeyCode::KeyZ);
        assert_eq!(s.button_for(KeyCode::KeyZ), Some(Button::B));
        assert_eq!(s.key_for(Button::A), None, "the key moved to B");
        assert!(default_keys().values().all(|k| key_from_name(k).is_some()));
        assert_eq!(
            (cap_text("ArrowUp").as_str(), cap_text("KeyZ").as_str(), cap_text("Numpad7").as_str()),
            ("↑", "Z", "7")
        );
        assert_eq!(cap_text("PageDown"), "PgDn");
    }

    #[test]
    fn zippity_keys_round_trip() {
        let mut s = Settings::default();
        assert!(s.zippity_keys.is_empty(), "the defaults are zippity::KEYS");
        s.zippity_keys.insert("Red".into(), "KeyQ".into());
        s.zippity_keys.insert("Home".into(), "Enter".into());
        let text = toml::to_string_pretty(&s).unwrap();
        let back = toml::from_str::<Settings>(&text).unwrap();
        assert_eq!(back.zippity_keys, s.zippity_keys);
        assert_eq!(back, s);
        assert!(back.zippity_keys.values().all(|k| key_from_name(k).is_some()));
        // A settings file from before has none.
        assert!(toml::from_str::<Settings>("volume = 0.5").unwrap().zippity_keys.is_empty());
    }

    #[test]
    fn recent_list_is_most_recent_first_and_bounded() {
        let mut s = Settings::default();
        for i in 0..10 {
            s.add_recent(Path::new(&format!("game{i}.bin")));
        }
        s.add_recent(Path::new("game5.bin"));
        assert_eq!(s.recent_carts.len(), MAX_RECENT);
        assert_eq!(s.recent_carts[0], Path::new("game5.bin"));
    }

    #[test]
    fn partial_files_fill_in_defaults() {
        let s: Settings = toml::from_str("volume = 0.25").unwrap();
        assert_eq!((s.volume, s.window_scale), (0.25, 0));
        assert!(!s.console_view, "the Leapster's is off unless chosen");
        assert!(s.console_view_twist, "the RockIt Twist's is on unless turned off");
    }

    #[test]
    fn lmax_layout_choices_are_kept() {
        use crate::two_screens::Layout;
        let s: Settings = toml::from_str("volume = 0.5").unwrap();
        assert!(s.lmax_tv_output.is_none() && !s.lmax_swap, "automatic, not swapped, unless chosen");
        assert!(s.lmax_tv_monitor.is_none() && !s.lmax_tv_fullscreen, "beside the main window, never full screen unless chosen");
        let s = Settings { lmax_tv_monitor: Some(r"\.\DISPLAY2".into()), lmax_tv_fullscreen: true, ..Default::default() };
        let back: Settings = toml::from_str(&toml::to_string_pretty(&s).unwrap()).unwrap();
        assert_eq!((back.lmax_tv_monitor, back.lmax_tv_fullscreen), (s.lmax_tv_monitor, true));
        for layout in Layout::ALL {
            let s = Settings { lmax_tv_output: Some(true), lmax_layout: layout, lmax_swap: true, ..Default::default() };
            let back: Settings = toml::from_str(&toml::to_string_pretty(&s).unwrap()).unwrap();
            assert_eq!((back.lmax_tv_output, back.lmax_layout, back.lmax_swap), (Some(true), layout, true));
        }
    }

    #[test]
    fn console_view_choice_is_kept() {
        let dir = std::env::temp_dir().join(format!("ribbit-settings-{}", std::process::id()));
        let path = dir.join("settings.toml");
        let s = Settings { console_view: true, console_view_twist: false, ..Default::default() };
        s.save(&path).unwrap();
        let back = Settings::load(&path);
        assert!(back.console_view && !back.console_view_twist);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
