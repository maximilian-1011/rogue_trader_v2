pub struct Character {
    name: String,
    rank: i32,
    weapon_skill: i32,
    ballistic_skill: i32,
    strength: i32,
    toughness: i32,
    agility: i32,
    intelligence: i32,
    perception: i32,
    willpower: i32,
    fellowship: i32,
    wounds: i32,
    fatepoints: i32,
    fatepoints_max: i32,
    xp: i32,
    xp_spent: i32,
    fatigue: i32,
    insanity: i32,
    corruption: i32,
    talents: Vec<Talent>,
    skills: Vec<Skill>,
    equipment: Vec<Equipment>,
}

impl Character {
    pub fn new(name: &str) -> Character {
        Character {
            name: name.to_owned(),
            rank: 1,
            weapon_skill: 25,
            ballistic_skill: 25,
            strength: 25,
            toughness: 25,
            agility: 25,
            intelligence: 25,
            perception: 25,
            willpower: 25,
            fellowship: 25,
            wounds: 0,
            fatigue: 0,
            fatepoints: 0,
            fatepoints_max: 0,
            insanity: 0,
            corruption: 0,
            xp: -400,
            xp_spent: -400,
            talents: get_talents(),
            skills: get_skills(),
            equipment: get_equipment(),
        }
    }

    pub fn update_score(&mut self, score: Score, val: i32) {
        match score {
            Score::Wounds => self.wounds += val,
            Score::FatepointMax => self.fatepoints_max += val,
            Score::Insanity => self.insanity += val,
            Score::Corruption => self.corruption += val,
            Score::Fatigue => self.fatigue += val,
            Score::Xp => self.xp += val,
            Score::XpSpent => self.xp_spent += val,
        }
    }

    pub fn update_attribute(&mut self, attribute: Attribute, val: i32) {
        match attribute {
            Attribute::WeaponSkill => self.weapon_skill += val,
            Attribute::BallisticSkill => self.ballistic_skill += val,
            Attribute::Strength => self.strength += val,
            Attribute::Toughness => self.toughness += val,
            Attribute::Agility => self.agility += val,
            Attribute::Intelligence => self.intelligence += val,
            Attribute::Perception => self.perception += val,
            Attribute::Willpower => self.willpower += val,
            Attribute::Fellowship => self.fellowship += val,
        }
    }

    pub fn add_skill(&mut self, skill: Skill) {
        self.skills.push(skill);
    }

    pub fn add_talent(&mut self, talent: Talent) {
        self.talents.push(talent);
    }

    pub fn add_equipment(&mut self, item: Equipment) {
        self.equipment.push(item);
    }

    pub fn spend_fatepoint(&mut self) {
        if self.fatepoints > 0 {
            self.fatepoints -= 1;
        } else {
            println!();
            println!("No more Fate Points to spend!");
            println!();
        }
    }

    pub fn regain_fatepoints(&mut self) {
        self.fatepoints = self.fatepoints_max
    }

    pub fn display(&self) {
        println!();
        println!("Name: {}", self.name);
        println!("Rank: {}", self.rank);
        println!();
        println!("Weapon Skill: {}", self.weapon_skill);
        println!("BallisticSkill: {}", self.ballistic_skill);
        println!("Strength: {}", self.strength);
        println!("Toughness: {}", self.toughness);
        println!("Agility: {}", self.agility);
        println!("Intelligence: {}", self.intelligence);
        println!("Perception: {}", self.perception);
        println!("Willpower: {}", self.willpower);
        println!("Fellowship: {}", self.fellowship);
        println!();
        println!("Wounds: {}", self.wounds);
        println!("Fate Points: {}/{}", self.fatepoints, self.fatepoints_max);
        println!("Insanity: {}", self.insanity);
        println!("Corruption: {}", self.corruption);
        println!();
        println!("XP: {}", self.xp);
        println!("XP Spent: {}", self.xp_spent);
        println!();
        println!("Basic Skills:");
        self.display_basic_skills();
        println!();
        println!("Trained Skills:");
        self.display_skills_by_training(Proficiency::Trained);
        println!();
        println!("Skills +10:");
        self.display_skills_by_training(Proficiency::Trained10);
        println!();
        println!("Skills +20");
        self.display_skills_by_training(Proficiency::Trained20);
        println!();
        println!("Talents:");
        self.display_talents();
        println!();
        println!("Equipment:");
        self.display_equipment();
    }

    fn display_basic_skills(&self) {
        let _ = self
            .skills
            .clone()
            .into_iter()
            .filter(|x| x.basic && matches!(x.proficiency, Proficiency::Trained))
            .map(|x| println!("{}", x.name));
    }

    fn display_skills_by_training(&self, proficiency: Proficiency) {
        match proficiency {
            Proficiency::Trained => {
                let _ = self
                    .skills
                    .clone()
                    .into_iter()
                    .filter(|x| matches!(x.proficiency, Proficiency::Trained) && !x.basic)
                    .map(|x| println!("{}", x.name));
            }
            Proficiency::Trained10 => {
                let _ = self
                    .skills
                    .clone()
                    .into_iter()
                    .filter(|x| matches!(x.proficiency, Proficiency::Trained10))
                    .map(|x| println!("{}", x.name));
            }
            Proficiency::Trained20 => {
                let _ = self
                    .skills
                    .clone()
                    .into_iter()
                    .filter(|x| matches!(x.proficiency, Proficiency::Trained20))
                    .map(|x| println!("{}", x.name));
            }
            Proficiency::Untrained => {}
        }
    }

    fn display_talents(&self) {
        let _ = self
            .talents
            .clone()
            .into_iter()
            .map(|x| println!("{}", x.name));
    }

    fn display_equipment(&self) {
        let _ = self.equipment.clone().into_iter().map(|x| match x {
            Equipment::Weapon {
                name,
                range: _,
                damage: _,
            } => println!("{}", name),
            Equipment::Armor {
                name,
                head: _,
                torso: _,
                arms: _,
                legs: _,
            } => println!("{}", name),
            Equipment::Gear { name } => println!("{}", name),
        });
    }

    pub fn display_talent_description(&self, name: &str) {
        let _ = self
            .talents
            .clone()
            .into_iter()
            .filter(|x| x.name == name)
            .map(|x| {
                println!("Name: {}", x.name);
                println!("Description: {}", x.description)
            });
    }

    pub fn roll(dice: i32) -> i32 {
        rand::random_range(1..=dice)
    }

    pub fn roll_attribute(&self, attribute: Attribute, roll: i32, halved: bool) -> i32 {
        match attribute {
            Attribute::WeaponSkill => {
                let val = self.weapon_skill;
                if halved {
                    ((val / 2) - roll) / 10
                } else {
                    (val - roll) / 10
                }
            }
            Attribute::BallisticSkill => {
                let val = self.ballistic_skill;
                if halved {
                    ((val / 2) - roll) / 10
                } else {
                    (val - roll) / 10
                }
            }
            Attribute::Strength => {
                let val = self.strength;
                if halved {
                    ((val / 2) - roll) / 10
                } else {
                    (val - roll) / 10
                }
            }
            Attribute::Toughness => {
                let val = self.toughness;
                if halved {
                    ((val / 2) - roll) / 10
                } else {
                    (val - roll) / 10
                }
            }
            Attribute::Agility => {
                let val = self.agility;
                if halved {
                    ((val / 2) - roll) / 10
                } else {
                    (val - roll) / 10
                }
            }
            Attribute::Intelligence => {
                let val = self.intelligence;
                if halved {
                    ((val / 2) - roll) / 10
                } else {
                    (val - roll) / 10
                }
            }
            Attribute::Perception => {
                let val = self.perception;
                if halved {
                    ((val / 2) - roll) / 10
                } else {
                    (val - roll) / 10
                }
            }
            Attribute::Willpower => {
                let val = self.willpower;
                if halved {
                    ((val / 2) - roll) / 10
                } else {
                    (val - roll) / 10
                }
            }
            Attribute::Fellowship => {
                let val = self.fellowship;
                if halved {
                    ((val / 2) - roll) / 10
                } else {
                    (val - roll) / 10
                }
            }
        }
    }

    pub fn roll_skill(&self, name: &str, roll: i32) -> i32 {
        let skill = self.skills.iter().find(|x| x.name == name);
        match skill {
            Some(s) => {
                if s.basic && matches!(s.proficiency, Proficiency::Untrained) {
                    self.roll_attribute(s.attribute.clone(), roll, true)
                } else {
                    self.roll_attribute(s.attribute.clone(), roll, false)
                }
            }
            None => 0,
        }
    }
}

#[derive(Clone)]
pub struct Talent {
    name: String,
    description: String,
}

impl Talent {
    pub fn new(name: &str, description: &str) -> Talent {
        Talent {
            name: name.to_owned(),
            description: description.to_owned(),
        }
    }
}

#[derive(Clone)]
pub struct Skill {
    name: String,
    basic: bool,
    proficiency: Proficiency,
    attribute: Attribute,
}

impl Skill {
    pub fn new(name: &str, basic: bool, proficiency: Proficiency, attribute: Attribute) -> Skill {
        Skill {
            name: name.to_owned(),
            basic,
            proficiency,
            attribute,
        }
    }
}

#[derive(Clone)]
pub enum Equipment {
    Weapon {
        name: String,
        range: i32,
        damage: Damage,
    },
    Armor {
        name: String,
        head: i32,
        torso: i32,
        arms: i32,
        legs: i32,
    },
    Gear {
        name: String,
    },
}

#[derive(Clone)]
pub enum Damage {
    Rending,
    Energy,
    Impact,
    Explosiv,
}

#[derive(Clone)]
pub enum Score {
    Wounds,
    FatepointMax,
    Corruption,
    Insanity,
    Fatigue,
    Xp,
    XpSpent,
}

#[derive(Clone)]
pub enum Attribute {
    WeaponSkill,
    BallisticSkill,
    Strength,
    Toughness,
    Agility,
    Intelligence,
    Perception,
    Willpower,
    Fellowship,
}

#[derive(Clone)]
pub enum Proficiency {
    Untrained,
    Trained,
    Trained10,
    Trained20,
}

fn get_talents() -> Vec<Talent> {
    Vec::new()
}

fn get_skills() -> Vec<Skill> {
    Vec::new()
}

fn get_equipment() -> Vec<Equipment> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increase_attribute() {
        let mut character = Character::new("Kasper");
        character.update_attribute(Attribute::Agility, 5);
        assert_eq!(30, character.agility);
    }

    #[test]
    fn decrease_attribute() {
        let mut character = Character::new("Kasper");
        character.update_attribute(Attribute::Agility, -5);
        assert_eq!(20, character.agility)
    }

    #[test]
    fn roll_success() {
        let mut character = Character::new("Kasper");
        character.add_skill(Skill::new(
            "Awareness",
            true,
            Proficiency::Trained,
            Attribute::Perception,
        ));
        let roll = 15;
        let success = character.roll_skill("Awareness", roll);
        assert_eq!(1, success);
    }

    #[test]
    fn roll_failure() {
        let mut character = Character::new("Kasper");
        character.add_skill(Skill::new(
            "Carouse",
            true,
            Proficiency::Untrained,
            Attribute::Toughness,
        ));
        let roll = 25;
        let failure = character.roll_skill("Carouse", roll);
        assert_eq!(-1, failure);
    }
}
