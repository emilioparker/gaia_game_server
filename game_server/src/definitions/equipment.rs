use super::Definition;
use super::card::{parse_skill_list, CardSkill};

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Equipment
{
    pub id: u32,
    pub name: String,
    pub equipment_type : String,
    pub slot: u32,
    pub armor_type: String,
    // pub skill: String,
    pub card_name:String, // the card gives the properties when using the basic attack

    pub bonus_type: String,
    pub bonus: u32,

    pub skills: String,

    #[serde(skip)]
    pub skill_list: Vec<CardSkill>,

    pub mana_cost: u16,
    pub stamina_cost: u16,
    pub hp_cost: u16,

    pub hit_range_factor: f32,

    pub store_location: String,
    pub store_cost : u16
}
pub struct BonusType(pub &'static str);
impl BonusType 
{
    pub const ATTACK: &'static str = "attack";
    pub const DEFENSE: &'static str = "defense";
}

impl Definition for Equipment
{
    fn fill_details(&mut self)
    {
        self.skill_list = parse_skill_list(&self.skills);
    }
}
