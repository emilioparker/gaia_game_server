use super::Definition;
use super::skills::{parse_skill_affinities, SkillAffinity};

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Card
{
    pub id: u32,
    pub name: String,
    pub card_type: String,
    pub damage_type: String,
    pub required_weapon_type: String,
    pub target_type: String,

    #[serde(skip)]
    pub damage_types: Vec<String>,

    pub strength_stat: f32,
    pub vitality_stat: f32,
    pub agility_stat: f32,
    pub will_stat: f32,

    pub equip_slot:u8, // 0 means not equippable, 1 is for the deck, the rest is for equipment.
    pub store_location: String,
    pub store_cost: u16,

    // el arma lo afecta
    pub cooldown:f32,
    pub mana_cost: u16,
    pub stamina_cost: u16,
    pub hit_range:f32,

    pub hits:u8,
    pub cast_time:u32,
    pub duration_time:f32,

    pub buff:String,
    pub effect_probability:f32,

    pub skills: String,

    #[serde(skip)]
    pub skill_list: Vec<SkillAffinity>,
}

impl Definition for Card
{
    fn fill_details(&mut self)
    {
        self.damage_types = self.damage_type
            .split(';')
            .map(|s| s.to_string())
            .collect();

        self.skill_list = parse_skill_affinities(&self.skills);
    }
}
