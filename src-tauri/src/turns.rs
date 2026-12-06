//! Turn detection: when a character's turn starts, Dofus makes its window
//! request attention (flash in the taskbar). This lets the app focus the
//! account automatically and learn the initiative order within a fight.

use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

use crate::config::SortMode;
use crate::state::{self, AppState};
use crate::{hotkeys, platform};

/// With no turns for this long, the fight is considered over.
const FIGHT_GAP: Duration = Duration::from_secs(180);

#[derive(Default)]
pub struct TurnLearner {
    current: Vec<String>,
    last: Option<Instant>,
}

impl TurnLearner {
    /// Records `key`'s turn. `prev_fg` is the account that had focus before:
    /// the focused window does not flash, so whoever was being played just
    /// played the previous turn. Returns the order of a complete round when a
    /// character plays for the second time.
    pub fn on_turn(&mut self, key: String, prev_fg: Option<String>) -> Option<Vec<String>> {
        let now = Instant::now();
        if self.last.is_none_or(|t| now.duration_since(t) > FIGHT_GAP) {
            self.current.clear();
        }
        self.last = Some(now);

        if self.current.contains(&key) {
            let round = std::mem::replace(&mut self.current, vec![key]);
            return (round.len() >= 2).then_some(round);
        }
        if let Some(p) = prev_fg {
            if p != key && !self.current.contains(&p) {
                self.current.push(p);
            }
        }
        self.current.push(key);
        None
    }
}

/// Reorders only the characters of the round, keeping the others in place.
pub fn apply_round(order: &mut Vec<String>, round: &[String]) {
    for k in round {
        if !order.contains(k) {
            order.push(k.clone());
        }
    }
    let slots: Vec<usize> = order
        .iter()
        .enumerate()
        .filter(|(_, k)| round.contains(k))
        .map(|(i, _)| i)
        .collect();
    for (slot, k) in slots.into_iter().zip(round) {
        order[slot] = k.clone();
    }
}

pub fn start(app: AppHandle) {
    let handle = app.clone();
    let ok = platform::start_attention_listener(Box::new(move |id| on_attention(&handle, id)));
    app.state::<AppState>().lock().turn_detection = ok;
}

fn on_attention(app: &AppHandle, id: u64) {
    let (auto_focus, changed) = {
        let st = app.state::<AppState>();
        let mut s = st.lock();
        let Some(w) = s.windows.iter().find(|w| w.id == id).cloned() else {
            return;
        };
        let prev = s
            .foreground
            .and_then(|f| s.windows.iter().find(|w| w.id == f))
            .filter(|w| w.character.is_some())
            .map(|w| w.key());
        s.turn = Some((id, Instant::now()));
        let mut changed = false;
        if w.character.is_some() {
            if let Some(round) = s.learner.on_turn(w.key(), prev) {
                if s.config.sort_mode == SortMode::Combat {
                    apply_round(&mut s.config.order, &round);
                    s.save();
                    changed = true;
                }
            }
        }
        (s.config.auto_focus_turn, changed)
    };
    if auto_focus {
        hotkeys::focus(app, id);
    }
    if changed {
        state::emit_snapshot(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn learns_round_with_focused_first_player() {
        let mut l = TurnLearner::default();
        // Playing A; B flashes, then C; in the next round A flashes.
        assert_eq!(l.on_turn("B".into(), Some("A".into())), None);
        assert_eq!(l.on_turn("C".into(), Some("B".into())), None);
        assert_eq!(
            l.on_turn("A".into(), Some("C".into())),
            Some(s(&["A", "B", "C"]))
        );
    }

    #[test]
    fn apply_round_keeps_other_positions() {
        let mut order = s(&["X", "C", "Y", "A", "B"]);
        apply_round(&mut order, &s(&["A", "B", "C"]));
        assert_eq!(order, s(&["X", "A", "Y", "B", "C"]));
    }
}
