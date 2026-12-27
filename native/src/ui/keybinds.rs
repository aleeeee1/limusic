//! The in-app keyboard shortcuts, made editable: what they are, their defaults, the combos a
//! machine changed, and the combo → action table the keystroke interceptor (`keys.rs`) reads.
//!
//! Separate from `hotkeys.rs`, which owns the *global* shortcuts registered with the OS: these fire
//! only while a window has focus, so a bare key is bindable. The web app kept the same map in
//! `localStorage`; here it is one settings row, carried by backups.
//!
//! A combo is the modifiers `Ctrl`/`Alt`/`Shift`/`Super` in that order and a key token, joined by
//! `+`: `Super+Shift+M`, `F5`, `;`. The token is what the platform's keystroke calls the key, so
//! the list shows exactly what the dispatcher matches.

use std::collections::HashMap;
use std::sync::Arc;

use gpui::{App, AppContext as _, Context, Entity, Global, Keystroke};
use limusic_core::state::AppState;

use super::keys::SEEK_SECS;
use super::{nav, toast};
use crate::i18n::{t, tf};

/// The settings row the overrides live under; `crates/core`'s backup list names it.
const KEY: &str = "native_keybinds";

const MAC: bool = cfg!(target_os = "macos");
/// The modifier the defaults hang off on this machine.
const PRIMARY: &str = if MAC { "Super" } else { "Ctrl" };

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Action {
    PlayPause,
    Next,
    Prev,
    SeekBack,
    SeekForward,
    Shuffle,
    Repeat,
    Like,
    Mute,
    VolumeUp,
    VolumeDown,
    Refresh,
    Search,
    NowPlaying,
    Sidebar,
    FindLibrary,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    QuitApp,
    ShowList,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    Playback,
    General,
}

impl Action {
    pub const ALL: [Action; 21] = [
        Action::PlayPause,
        Action::Next,
        Action::Prev,
        Action::SeekBack,
        Action::SeekForward,
        Action::Shuffle,
        Action::Repeat,
        Action::Like,
        Action::Mute,
        Action::VolumeUp,
        Action::VolumeDown,
        Action::Refresh,
        Action::Search,
        Action::NowPlaying,
        Action::Sidebar,
        Action::FindLibrary,
        Action::ZoomIn,
        Action::ZoomOut,
        Action::ZoomReset,
        Action::QuitApp,
        Action::ShowList,
    ];

    /// The stored name, also the row's id in the list and the key in the saved map.
    pub fn id(self) -> &'static str {
        match self {
            Action::PlayPause => "play_pause",
            Action::Next => "next",
            Action::Prev => "prev",
            Action::SeekBack => "seek_back",
            Action::SeekForward => "seek_forward",
            Action::Shuffle => "shuffle",
            Action::Repeat => "repeat",
            Action::Like => "like",
            Action::Mute => "mute",
            Action::VolumeUp => "volume_up",
            Action::VolumeDown => "volume_down",
            Action::Refresh => "refresh",
            Action::Search => "search",
            Action::NowPlaying => "now_playing",
            Action::Sidebar => "sidebar",
            Action::FindLibrary => "find_library",
            Action::ZoomIn => "zoom_in",
            Action::ZoomOut => "zoom_out",
            Action::ZoomReset => "reset_zoom",
            Action::QuitApp => "quit_app",
            Action::ShowList => "show_list",
        }
    }

    pub fn from_id(id: &str) -> Option<Action> {
        Action::ALL.into_iter().find(|a| a.id() == id)
    }

    pub fn group(self) -> Group {
        match self {
            Action::PlayPause
            | Action::Next
            | Action::Prev
            | Action::SeekBack
            | Action::SeekForward
            | Action::Shuffle
            | Action::Repeat
            | Action::Like
            | Action::Mute
            | Action::VolumeUp
            | Action::VolumeDown => Group::Playback,
            _ => Group::General,
        }
    }

    /// The row's title, in the app's language.
    pub fn title(self) -> String {
        match self {
            Action::PlayPause => t("dialogs.shortcuts.play_pause"),
            Action::Next => t("dialogs.shortcuts.next_song"),
            Action::Prev => t("dialogs.shortcuts.previous_song"),
            Action::SeekBack => {
                let secs = SEEK_SECS.to_string();
                tf("player.skip_back", &[("seconds", &secs)])
            }
            Action::SeekForward => {
                let secs = SEEK_SECS.to_string();
                tf("player.skip_forward", &[("seconds", &secs)])
            }
            Action::Shuffle => t("dialogs.shortcuts.shuffle_queue"),
            Action::Repeat => t("dialogs.shortcuts.toggle_repeat"),
            Action::Like => t("dialogs.shortcuts.like_song"),
            Action::Mute => t("dialogs.shortcuts.mute_unmute"),
            Action::VolumeUp => t("dialogs.shortcuts.volume_up"),
            Action::VolumeDown => t("dialogs.shortcuts.volume_down"),
            Action::Refresh => t("dialogs.shortcuts.refresh_page"),
            Action::Search => t("dialogs.shortcuts.search_anywhere"),
            Action::NowPlaying => t("dialogs.shortcuts.toggle_now_playing"),
            Action::Sidebar => t("dialogs.shortcuts.toggle_sidebar"),
            Action::FindLibrary => t("sidebar.find"),
            Action::ZoomIn => t("dialogs.shortcuts.zoom_in"),
            Action::ZoomOut => t("dialogs.shortcuts.zoom_out"),
            Action::ZoomReset => t("dialogs.shortcuts.reset_zoom"),
            Action::QuitApp => t("dialogs.shortcuts.quit_app"),
            Action::ShowList => t("dialogs.shortcuts.show_this_list"),
        }
    }

    /// The combos it answers to out of the box, in the list's order.
    pub fn defaults(self) -> Vec<String> {
        let m = PRIMARY;
        match self {
            Action::PlayPause => vec!["Space".into(), ";".into()],
            Action::Next => vec![format!("{m}+F")],
            Action::Prev => vec![format!("{m}+D")],
            Action::SeekBack => vec!["Left".into()],
            Action::SeekForward => vec!["Right".into()],
            Action::Shuffle => vec![format!("{m}+S")],
            Action::Repeat => vec![format!("{m}+R")],
            Action::Like => vec![format!("{m}+L")],
            // macOS keeps ⌘M for "minimize the window", so mute asks for Shift on top there.
            Action::Mute => {
                vec![if MAC { format!("{m}+Shift+M") } else { format!("{m}+M") }]
            }
            Action::VolumeUp => vec!["Up".into(), format!("{m}+.")],
            Action::VolumeDown => vec!["Down".into(), format!("{m}+,")],
            Action::Refresh => vec!["F5".into()],
            Action::Search => vec![format!("{m}+K")],
            Action::NowPlaying => vec![format!("{m}+E")],
            Action::Sidebar => vec![format!("{m}+B")],
            Action::FindLibrary => vec![format!("{m}+Shift+F")],
            // `=` is the key `+` is on in most layouts, so ⌘= zooms in as in a browser; `+` is a
            // layout's own plus (or Shift+=) and folds onto the same token.
            Action::ZoomIn => vec![format!("{m}+=")],
            Action::ZoomOut => vec![format!("{m}+-")],
            Action::ZoomReset => vec![format!("{m}+0")],
            Action::QuitApp => vec![format!("{m}+Q")],
            // macOS keeps ⌘H for "hide the window", so the list answers to ⌘/ there.
            Action::ShowList => {
                vec![if MAC { format!("{m}+/") } else { format!("{m}+H") }]
            }
        }
    }
}

/// Whether a key token is a function key (`f1`–`f24`).
pub(super) fn is_fkey(key: &str) -> bool {
    key.len() > 1
        && key.starts_with('f')
        && key[1..].parse::<u32>().is_ok_and(|n| (1..=24).contains(&n))
}

/// A keystroke's key as a combo token.
fn key_token(k: &Keystroke) -> Option<String> {
    let key = k.key.as_str();
    let token = match key {
        "space" => "Space".to_owned(),
        "left" | "right" | "up" | "down" | "home" | "end" | "insert" | "delete" | "enter"
        | "tab" | "backspace" => {
            let mut cs = key.chars();
            cs.next().map_or_else(String::new, |f| f.to_uppercase().chain(cs).collect())
        }
        "pageup" => "PageUp".to_owned(),
        "pagedown" => "PageDown".to_owned(),
        f if is_fkey(f) => f.to_uppercase(),
        // The shifted characters fold onto the key they are typed from: `>` is Shift+`.` on a US
        // layout, and one binding has always answered to both `⌘>` and `⌘.`.
        ">" => ".".to_owned(),
        "<" => ",".to_owned(),
        "+" => "=".to_owned(),
        c if c.chars().count() == 1 => c.to_uppercase(),
        _ => return None,
    };
    Some(token)
}

/// A keystroke as a combo: `Super+Shift+M`, `Space`, `;`. `None` for a key with no token.
pub(super) fn combo_of(k: &Keystroke) -> Option<String> {
    let key = key_token(k)?;
    let m = &k.modifiers;
    let mut parts: Vec<&str> = Vec::new();
    if m.control {
        parts.push("Ctrl");
    }
    if m.alt {
        parts.push("Alt");
    }
    if m.shift {
        parts.push("Shift");
    }
    if m.platform {
        parts.push("Super");
    }
    parts.push(&key);
    Some(parts.join("+"))
}

/// The form two combos compare equal in: modifiers in one order, the key case-folded, Shift dropped
/// on `.` `,` `=`.
pub(super) fn normalize(combo: &str) -> String {
    let (mut ctrl, mut alt, mut shift, mut platform) = (false, false, false, false);
    let mut key = String::new();
    for part in combo.split('+').map(str::trim).filter(|p| !p.is_empty()) {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" | "option" => alt = true,
            "shift" => shift = true,
            "super" | "cmd" | "command" | "meta" | "platform" => platform = true,
            _ => key = part.to_ascii_lowercase(),
        }
    }
    if matches!(key.as_str(), "." | "," | "=") {
        shift = false;
    }
    let mut parts: Vec<&str> = Vec::new();
    if ctrl {
        parts.push("ctrl");
    }
    if alt {
        parts.push("alt");
    }
    if shift {
        parts.push("shift");
    }
    if platform {
        parts.push("super");
    }
    parts.push(&key);
    parts.join("+")
}

/// Whether the dispatcher will ever fire the combo: the recorder refuses what it would drop.
pub(super) fn bindable(combo: &str) -> bool {
    let parts: Vec<&str> = combo.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    let Some((key, mods)) = parts.split_last() else { return false };
    if key.is_empty() {
        return false;
    }
    let is = |names: &[&str]| mods.iter().any(|m| names.contains(&m.to_ascii_lowercase().as_str()));
    let primary = is(&["ctrl", "control", "super", "cmd", "command", "meta", "platform"]);
    let alt = is(&["alt", "option"]);
    let shift = is(&["shift"]);
    if primary && alt {
        return false;
    }
    // Shift with nothing else is a character or a caret movement, not a command; an F-key is the
    // exception because nothing types with it.
    !(shift && !primary && !alt && !is_fkey(&key.to_ascii_lowercase()))
}

/// A combo as one string for the list: `⌘⇧M` on macOS, `Ctrl+Shift+M` elsewhere.
pub(super) fn format(combo: &str) -> String {
    let parts: Vec<&str> = combo.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    let Some((key, mods)) = parts.split_last() else { return String::new() };
    let label = match *key {
        "." => ">",
        "," => "<",
        "=" => "+",
        "Left" => "←",
        "Right" => "→",
        "Up" => "↑",
        "Down" => "↓",
        other => other,
    };
    if !MAC {
        let mut out = mods.join("+");
        if !out.is_empty() {
            out.push('+');
        }
        out.push_str(label);
        return out;
    }
    let mut out = String::new();
    for m in mods {
        out.push_str(match *m {
            "Ctrl" => "⌃",
            "Alt" => "⌥",
            "Shift" => "⇧",
            "Super" => "⌘",
            other => other,
        });
    }
    out.push_str(label);
    out
}

/// The editable bindings: the saved overrides and the row a new combination is being recorded for.
/// One entity, like the global hotkeys', which the list and the dispatcher both read.
#[derive(Default)]
pub(super) struct Keybinds {
    /// action id → the combos the user put there (absent: the defaults).
    overrides: HashMap<String, Vec<String>>,
    /// The row recording a new combination, while the list is open.
    pub recording: Option<Action>,
}

struct Global_(Entity<Keybinds>);
impl Global for Global_ {}

pub(super) fn entity(cx: &App) -> Entity<Keybinds> {
    cx.global::<Global_>().0.clone()
}

pub(super) fn init(state: &Arc<AppState>, cx: &mut App) {
    let raw =
        state.db.get_setting(KEY).and_then(|v| serde_json::from_str::<serde_json::Value>(&v).ok());
    let mut overrides: HashMap<String, Vec<String>> = HashMap::new();
    if let Some(map) = raw.and_then(|v| v.as_object().cloned()) {
        for (id, value) in map {
            let Some(a) = Action::from_id(&id) else { continue };
            let Some(list) = value.as_array() else { continue };
            let combos: Vec<String> =
                list.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect();
            if !combos.is_empty() {
                overrides.insert(a.id().to_owned(), combos);
            }
        }
    }
    let e = cx.new(|_| Keybinds { overrides: sanitize(overrides), recording: None });
    cx.set_global(Global_(e));
}

/// Keep only what the editor could have left behind: a known action, bindable combos, and no combo
/// on two actions. The settings row is user-writable, and a value from a hand-edit (or an older
/// build) must not leave a row on a combo the dispatcher drops or shadow the action that owns it.
fn sanitize(overrides: HashMap<String, Vec<String>>) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    for (id, combos) in overrides {
        if Action::from_id(&id).is_none() {
            continue;
        }
        let mut kept: Vec<String> = Vec::new();
        for c in combos {
            if !bindable(&c) {
                continue;
            }
            let n = normalize(&c);
            if kept.iter().any(|k| normalize(k) == n) {
                continue;
            }
            kept.push(c);
        }
        if !kept.is_empty() {
            out.insert(id, kept);
        }
    }
    // A hand-edited file can put two actions on one combo. Drop the override that clashes with
    // another action's combos (defaults included) until none does; dropping one restores its
    // defaults, which can clash in turn, so this repeats.
    loop {
        let mut clash: Option<String> = None;
        'outer: for id in out.keys() {
            let Some(a) = Action::from_id(id) else { continue };
            let mine: Vec<String> = out[id].iter().map(|c| normalize(c)).collect();
            for other in Action::ALL {
                if other == a {
                    continue;
                }
                let theirs: Vec<String> = match out.get(other.id()) {
                    Some(v) => v.iter().map(|c| normalize(c)).collect(),
                    None => other.defaults().iter().map(|c| normalize(c)).collect(),
                };
                if mine.iter().any(|m| theirs.contains(m)) {
                    clash = Some(id.clone());
                    break 'outer;
                }
            }
        }
        match clash {
            Some(id) => {
                out.remove(&id);
            }
            None => break,
        }
    }
    out
}

impl Keybinds {
    /// The combos an action answers to.
    pub fn combos(&self, a: Action) -> Vec<String> {
        self.overrides.get(a.id()).cloned().unwrap_or_else(|| a.defaults())
    }

    pub fn is_default(&self, a: Action) -> bool {
        !self.overrides.contains_key(a.id())
    }

    /// The action a combo is bound to, if any.
    pub fn action_for(&self, combo: &str) -> Option<Action> {
        let want = normalize(combo);
        Action::ALL.into_iter().find(|a| self.combos(*a).iter().any(|c| normalize(c) == want))
    }

    /// How the action's keys read in the list: `Space or ;`, `⌘⇧M`.
    pub fn label(&self, a: Action) -> String {
        self.combos(a).iter().map(|c| format(c)).collect::<Vec<_>>().join(" or ")
    }

    /// Start recording `a`'s new combination.
    pub fn record(&mut self, a: Action, cx: &mut Context<Self>) {
        self.recording = Some(a);
        cx.notify();
    }

    /// Stop recording, keeping what was bound.
    pub fn stop_recording(&mut self, cx: &mut Context<Self>) {
        if self.recording.take().is_some() {
            cx.notify();
        }
    }

    /// A key pressed while recording: Escape alone cancels, anything else becomes the row's combo
    /// when the dispatcher could fire it and no other action holds it.
    pub fn recorded(&mut self, k: &Keystroke, cx: &mut Context<Self>) {
        let Some(a) = self.recording else { return };
        if k.key == "escape" && !k.modifiers.modified() {
            self.recording = None;
            cx.notify();
            return;
        }
        let Some(combo) = combo_of(k) else { return };
        self.recording = None;
        self.set(a, combo, cx);
    }

    pub fn set(&mut self, a: Action, combo: String, cx: &mut Context<Self>) {
        if !bindable(&combo) {
            toast::error(cx, t("settings.keybinds.unbindable"));
            cx.notify();
            return;
        }
        let want = normalize(&combo);
        if let Some(other) = Action::ALL
            .into_iter()
            .find(|o| *o != a && self.combos(*o).iter().any(|c| normalize(c) == want))
        {
            toast::error(cx, tf("settings.keybinds.conflict", &[("action", &other.title())]));
            cx.notify();
            return;
        }
        self.overrides.insert(a.id().to_owned(), vec![combo]);
        self.save(cx);
        cx.notify();
    }

    pub fn reset(&mut self, a: Action, cx: &mut Context<Self>) {
        self.overrides.remove(a.id());
        let kept = std::mem::take(&mut self.overrides);
        self.overrides = sanitize(kept);
        self.save(cx);
        cx.notify();
    }

    pub fn reset_all(&mut self, cx: &mut Context<Self>) {
        self.overrides.clear();
        self.save(cx);
        cx.notify();
    }

    fn save(&self, cx: &App) {
        let map: serde_json::Map<String, serde_json::Value> = self
            .overrides
            .iter()
            .map(|(k, v)| {
                let list = serde_json::Value::Array(v.iter().cloned().map(Into::into).collect());
                (k.clone(), list)
            })
            .collect();
        nav::state(cx).db.set_setting(KEY, &serde_json::Value::Object(map).to_string());
    }
}
