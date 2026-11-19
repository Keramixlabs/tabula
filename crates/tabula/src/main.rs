//! tabula — a chromeless, Wayland-native note taker on Rune.
//!
//! `cargo run -p tabula` opens the window. Every launch opens **Focus mode** (GLOSSARY):
//! no sidebars, no menus, one fresh note surface and one status line — nothing else.
//! Tests drive this same app headlessly through Rune's in-test `Runtime`, no display needed.

use rune::tok;
use rune::{AppSpec, Cx, El, col, el};

/// Focus mode's one strip of permanent chrome: the status line (GLOSSARY). Its contents —
/// title, save dot, word count — arrive with the status-line ticket.
const STATUS_LINE_HEIGHT: f32 = 28.0;

/// Focus mode holds nothing yet: every launch opens one fresh, blank note, and nothing about it
/// is on screen. State grows with the capture loop (ticket 02).
#[derive(Default)]
struct State;

fn view(_s: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let note = el()
        .key("note")
        .grow(1.0)
        .w_full()
        .fill(t.bg);
    let status_line = el()
        .key("status-line")
        .w_full()
        .h(STATUS_LINE_HEIGHT)
        .fill(t.card);
    col()
        .key("focus-mode")
        .w_full()
        .h_full()
        .fill(t.bg)
        .child(note)
        .child(status_line)
}

fn main() {
    rune::run(AppSpec::<State> {
        ..AppSpec::new("tabula", (640.0, 480.0), State::default, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    /// Every launch opens Focus mode: the first rendered frame shows a blank note surface
    /// and the status-line strip, both findable by key, laid out across the window.
    #[test]
    fn a_fresh_launch_renders_focus_mode() {
        let mut rt = Runtime::new(State::default(), view, (640.0, 480.0), Env { system_dark: true, scale: 1.0 });
        rt.frame(0.0);

        let (_, status_y) = rt.find("status-line").expect("the status line is findable by key");
        let status = rt.presented("status-line").expect("the status line is presented").0;
        assert_eq!(status, [0.0, 480.0 - STATUS_LINE_HEIGHT, 640.0, STATUS_LINE_HEIGHT]);
        assert!(status_y > 480.0 - STATUS_LINE_HEIGHT, "the status line sits at the bottom");

        let note = rt.presented("note").expect("the note surface is presented").0;
        assert_eq!(note, [0.0, 0.0, 640.0, 480.0 - STATUS_LINE_HEIGHT], "the note surface fills everything above the status line");
    }
}
