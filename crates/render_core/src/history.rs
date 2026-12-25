//! Undo and redo over whole states, for an editor that shows its state again every frame.

/// The most steps kept; the oldest goes first.
const STEPS: usize = 200;

/// The states before and after the one on screen. The editor says every frame what is there, and changes become steps by
/// themselves: all of one drag is one step.
#[derive(Clone, Debug, Default)]
pub struct History<T> {
    /// The state after the last step; none before the first frame.
    settled: Option<T>,
    before: Vec<T>,
    after: Vec<T>,
}

impl<T: Clone + PartialEq> History<T> {
    /// Forgets every step: `now` is where they start, as after a load.
    pub fn start(&mut self, now: T) {
        self.settled = Some(now);
        self.before.clear();
        self.after.clear();
    }

    /// Takes note of the state `now`. While `held`, a drag or a text field goes on, and its step waits for the end.
    pub fn observe(&mut self, now: &T, held: bool) {
        let Some(settled) = &mut self.settled else {
            return self.start(now.clone());
        };
        if held || settled == now {
            return;
        }
        self.before.push(std::mem::replace(settled, now.clone()));
        if self.before.len() > STEPS {
            self.before.remove(0);
        }
        self.after.clear();
    }

    /// The state a step back, which the caller puts on screen.
    pub fn undo(&mut self) -> Option<T> {
        Self::step(&mut self.settled, &mut self.before, &mut self.after)
    }

    /// The state [`Self::undo`] left; a change since then has forgotten it.
    pub fn redo(&mut self) -> Option<T> {
        Self::step(&mut self.settled, &mut self.after, &mut self.before)
    }

    fn step(settled: &mut Option<T>, from: &mut Vec<T>, to: &mut Vec<T>) -> Option<T> {
        let state = from.pop()?;
        to.extend(settled.replace(state.clone()));
        Some(state)
    }

    pub fn can_undo(&self) -> bool {
        !self.before.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.after.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(states: &[i32]) -> History<i32> {
        let mut history = History::default();
        for state in states {
            history.observe(state, false);
        }
        history
    }

    #[test]
    fn steps_go_back_and_forth_and_a_new_one_forgets_what_was_undone() {
        let mut history = seen(&[1, 1, 2, 3]);
        assert!(history.can_undo() && !history.can_redo());
        assert_eq!(history.undo(), Some(2));
        assert_eq!(history.undo(), Some(1));
        assert_eq!(history.undo(), None);
        assert!(!history.can_undo());
        assert_eq!(history.redo(), Some(2));
        history.observe(&2, false);
        assert!(history.can_redo(), "showing the undone state is no step");
        history.observe(&9, false);
        assert_eq!(history.redo(), None);
        assert_eq!(history.undo(), Some(2));
    }

    #[test]
    fn a_whole_drag_is_one_step() {
        let mut history = seen(&[1]);
        for state in 2..50 {
            history.observe(&state, true);
        }
        assert!(!history.can_undo());
        history.observe(&50, false);
        assert_eq!(history.undo(), Some(1));
        assert_eq!(history.redo(), Some(50));
    }

    #[test]
    fn the_oldest_steps_go_and_a_new_start_forgets_all() {
        let states: Vec<i32> = (0..STEPS as i32 + 11).collect();
        let mut history = seen(&states);
        let mut last = None;
        while let Some(state) = history.undo() {
            last = Some(state);
        }
        assert_eq!(last, Some(10));
        history.start(5);
        assert!(!history.can_undo() && !history.can_redo());
    }
}
