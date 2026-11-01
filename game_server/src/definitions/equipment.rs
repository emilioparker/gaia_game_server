use super::Definition;
use super::skills::{parse_skill_affinities, BonusTarget, SkillAffinity};

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Equipment
{
    pub id: u32,
    pub name: String,
    pub equipment_type : String,
    pub slot: u32,
    pub armor_type: String,
    pub card_name:String, // the card gives the properties when using the basic attack

    pub bonus_target: BonusTarget,
    pub bonus: u32,

    pub skills: String,

    #[serde(skip)]
    pub skill_list: Vec<SkillAffinity>,

    pub weight: u16,
    pub mana_cost: u16,
    pub stamina_cost: u16,
    pub hp_cost: u16,

    pub hit_range_factor: f32,


    pub store_location: String,
    pub store_cost : u16
}

impl Definition for Equipment
{
    fn fill_details(&mut self)
    {
        self.skill_list = parse_skill_affinities(&self.skills);
    }
}
