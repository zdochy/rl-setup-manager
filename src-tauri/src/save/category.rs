//! Categories: the groups of managed fields a player can take from different presets.
//! This is the only place that says which field belongs to which category.

use super::settings::{CAMERA, CONTROLS, Field, GAMEPAD, GAMEPLAY, PC, VIDEO};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Camera,
    KeyboardMouse,
    Controller,
    Video,
    Gameplay,
}

pub const ALL: [Category; 5] = [
    Category::Camera,
    Category::KeyboardMouse,
    Category::Controller,
    Category::Video,
    Category::Gameplay,
];

impl Category {
    /// The name used in preset files and in calls from the front.
    pub fn id(self) -> &'static str {
        match self {
            Self::Camera => "camera",
            Self::KeyboardMouse => "keyboard-mouse",
            Self::Controller => "controller",
            Self::Video => "video",
            Self::Gameplay => "gameplay",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Camera => "Camera",
            Self::KeyboardMouse => "Keyboard & mouse",
            Self::Controller => "Controller",
            Self::Video => "Video",
            Self::Gameplay => "Gameplay",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        ALL.into_iter().find(|c| c.id() == id)
    }

    /// The category of a save class (`None` for a class we do not manage).
    pub fn of_class(class: &str) -> Option<Self> {
        match class {
            c if c == CAMERA => Some(Self::Camera),
            c if c == PC => Some(Self::KeyboardMouse),
            c if c == GAMEPAD || c == CONTROLS => Some(Self::Controller),
            c if c == VIDEO => Some(Self::Video),
            c if c == GAMEPLAY => Some(Self::Gameplay),
            _ => None,
        }
    }

    pub fn of(field: &Field) -> Self {
        // Every managed class has a category: a new class must be added above.
        Self::of_class(field.class).expect("every managed field belongs to a category")
    }
}

/// What the front needs to draw the category rows.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct CategoryInfo {
    pub id: &'static str,
    pub label: &'static str,
}

pub fn list() -> Vec<CategoryInfo> {
    ALL.iter()
        .map(|c| CategoryInfo {
            id: c.id(),
            label: c.label(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::settings::FIELDS;

    #[test]
    fn every_field_has_exactly_one_category_and_every_category_has_fields() {
        for c in ALL {
            assert!(
                FIELDS.iter().any(|f| Category::of(f) == c),
                "{c:?} is empty"
            );
            assert_eq!(Category::from_id(c.id()), Some(c));
        }
        assert_eq!(Category::from_id("nope"), None);
    }

    #[test]
    fn bindings_and_vibration_are_in_the_right_categories() {
        let of = |name: &str| {
            let f = FIELDS.iter().find(|f| f.name == name).unwrap();
            Category::of(f)
        };
        assert_eq!(of("PCBindings"), Category::KeyboardMouse);
        assert_eq!(of("GamepadBindings"), Category::Controller);
        assert_eq!(of("ForceFeedbackMode"), Category::Controller);
        assert_eq!(of("PickupActivationBuffer"), Category::Gameplay);
        assert_eq!(of("MaxFPS"), Category::Video);
    }
}
