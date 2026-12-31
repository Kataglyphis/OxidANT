//! The Kataglyphis look: whatever is open, no rectangle has a round corner and no menu draws a circle.

use egui::{Color32, CornerRadius, Shape};

use super::*;
use crate::ui::palette as pal;

#[derive(Default)]
struct Look {
    rounded: Vec<Rect>,
    circles: usize,
    fills: Vec<Color32>,
}

impl Look {
    fn add(&mut self, shape: &Shape) {
        match shape {
            Shape::Rect(shape) => {
                self.fills.push(shape.fill);
                if shape.corner_radius != CornerRadius::ZERO {
                    self.rounded.push(shape.rect);
                }
            }
            Shape::Circle(_) => self.circles += 1,
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| self.add(shape)),
            _ => {}
        }
    }
}

/// Three passes: a new window lays its contents out in an unseen first one.
fn square_look(studio: &mut Harness, what: &str) -> Look {
    studio.frame(Vec::new());
    studio.frame(Vec::new());
    let (_, full) = studio.painted_frame(Vec::new());
    let mut look = Look::default();
    for clipped in &full.shapes {
        look.add(&clipped.shape);
    }
    full.drop_without_applying_deltas();
    assert!(look.rounded.is_empty(), "{what} rounds {:?}", look.rounded);
    look
}

#[test]
fn every_tab_and_window_is_square() {
    let mut studio = Harness::new((1600.0, 900.0), 1.0);
    studio.progress = Some(LoadProgress {
        name: "Colosseum".to_owned(),
        stage: LoadStage::Fetching,
        fraction: Some(0.42),
    });
    for object in SceneObject::ALL {
        for profiler_tab in [0, 1] {
            studio.editor.select(object);
            studio.editor.profiler_tab = profiler_tab;
            square_look(
                &mut studio,
                &format!("{object:?}, profiler tab {profiler_tab}"),
            );
        }
    }
    studio.editor.show_about();
    let about = square_look(&mut studio, "About");
    assert!(about.fills.contains(&pal::POPUP), "About has another fill");
}

#[test]
fn an_open_menu_wears_the_cpp_popup_and_adds_no_circle() {
    for path in [&["File"][..], &["View", "UI scale"], &["Render"], &["Help"]] {
        let mut studio = Harness::new((1600.0, 900.0), 1.0);
        // egui fades a menu in over a few frames, which blends its fill.
        studio
            .ctx
            .all_styles_mut(|style| style.animation_time = 0.0);
        let closed = square_look(&mut studio, "the closed menus");
        assert!(!closed.fills.contains(&pal::POPUP));
        for title in path {
            click_text(&mut studio, title);
            let open = square_look(&mut studio, title);
            assert!(open.fills.contains(&pal::POPUP), "{title} stayed shut");
            assert_eq!(open.circles, closed.circles, "{title} draws a circle");
        }
    }
}
