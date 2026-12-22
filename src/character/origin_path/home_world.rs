use crate::character::core;
pub struct Homeworld {
    name: String,
    characteristic_modifiers: Vec<(core::Attribute, i32)>,
    talents: Vec<core::Talent>,
    wounds_bonus: i32,
    starting_fate_points: i32,
}

impl Homeworld {
    pub fn new(
        name: &str,
        characteristic_modifiers: Vec<(core::Attribute, i32)>,
        talents: Vec<core::Talent>,
        wounds_bonus: i32,
    ) -> Homeworld {
        Homeworld {
            name: name.to_owned(),
            characteristic_modifiers,
            talents,
            wounds_bonus,
            starting_fate_points: 0,
        }
    }
}

pub fn get_home_worlds() -> Vec<Homeworld> {
    Vec::new()
}
