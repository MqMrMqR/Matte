use crate::{
    model::{Animation, Effect},
    native::Window,
};
use std::{collections::HashMap, time::Instant};

fn progress(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

struct Transition {
    animation: Animation,
    start: Instant,
    from: f32,
    on: bool,
}
impl Transition {
    fn value(&self) -> f32 {
        let to = if self.on { 1. } else { 0. };
        self.from
            + (to - self.from)
                * progress(self.start.elapsed().as_secs_f32() * 1000. / self.animation.ms as f32)
    }
}

/// Fading windows stay alive until the last frame. No sleeps on the UI thread.
#[derive(Default)]
pub struct Motion {
    transitions: HashMap<usize, Transition>,
    retired: Vec<Window>,
}
impl Motion {
    pub fn pending(&self) -> bool {
        !self.transitions.is_empty()
    }
    pub fn show(&mut self, w: &Window, on: bool, animation: Animation) {
        let id = w.h as usize;
        let prev = self.transitions.remove(&id);
        if animation.effect == Effect::Off {
            w.frame(Effect::Off, 1.);
            w.visible(on);
            return;
        }
        let from = prev.map(|f| f.value()).unwrap_or(if on { 0. } else { 1. });
        w.frame(animation.effect, from);
        if on {
            w.visible(true)
        }
        self.transitions.insert(
            id,
            Transition {
                start: Instant::now(),
                animation,
                from,
                on,
            },
        );
    }
    pub fn retire(&mut self, wins: Vec<Window>, animate: Animation) {
        for w in wins {
            self.show(&w, false, animate);
            if animate.effect != Effect::Off {
                self.retired.push(w)
            }
        }
    }
    pub fn tick<'a>(&mut self, live: impl Iterator<Item = &'a Window>) -> bool {
        let mut update = |w: &Window| {
            let id = w.h as usize;
            if let Some(f) = self.transitions.get(&id) {
                if f.start.elapsed().as_millis() >= f.animation.ms as u128 {
                    if !f.on {
                        w.visible(false)
                    }
                    w.frame(Effect::Off, 1.);
                    self.transitions.remove(&id);
                } else {
                    w.frame(f.animation.effect, f.value())
                }
            }
        };
        live.for_each(&mut update);
        self.retired.iter().for_each(update);
        self.retired
            .retain(|w| self.transitions.contains_key(&(w.h as usize)));
        self.pending()
    }
    pub fn finish<'a>(&mut self, live: impl Iterator<Item = &'a Window>) {
        for w in live {
            if let Some(f) = self.transitions.get(&(w.h as usize)) {
                w.frame(Effect::Off, 1.);
                w.visible(f.on)
            }
        }
        self.retired.clear();
        self.transitions.clear();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoints_and_order() {
        assert_eq!(progress(0.), 0.);
        assert_eq!(progress(0.5), 0.5);
        assert_eq!(progress(10.), 1.);
        for n in 0..20 {
            assert!(progress(n as f32 / 20.) <= progress((n + 1) as f32 / 20.))
        }
    }
}
