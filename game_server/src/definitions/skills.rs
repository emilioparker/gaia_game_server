use std::collections::HashMap;
use super::Definition;

#[derive(Debug, Clone)]
pub struct SkillAffinity
{
    pub name: String,
    pub weight: f32,
}

// parses entries like "sword_skill:1;bow_skill:0.5"
pub fn parse_skill_affinities(skills: &str) -> Vec<SkillAffinity>
{
    skills
        .split(';')
        .filter_map(|entry| {
            let (name, weight) = entry.split_once(':')?;
            Some(SkillAffinity {
                name: name.to_string(),
                weight: weight.parse().unwrap_or(0f32),
            })
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct SkillCostAndPoints
{
    pub points: u16,
    pub first_rank_cost: u16,
    pub second_rank_cost: u16,
}

impl Default for SkillCostAndPoints
{
    fn default() -> Self
    {
        SkillCostAndPoints { points: 0, first_rank_cost: 0, second_rank_cost: 0 }
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Skill
{
    pub id: u32,
    pub name: String,
    pub bonus_target: BonusTarget,
    pub initiate: String,
    pub tank: String,
    pub warrior: String,
    pub mage: String,
    #[serde(skip)]
    pub profession_costs: HashMap<String, SkillCostAndPoints>,
    #[serde(skip)]
    pub profession_costs_by_id: Vec<SkillCostAndPoints>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BonusTarget
{
    Attack,
    Defense,
    Speed,
    ManaCostReduction,
    StaminaCostReduction,
    HealthRegenerationRate,
    ManaRegenerationRate,
    StaminaRegenerationRate,
    None,
}

impl BonusTarget
{
    // maps a string to its matching bonus target, None if it doesn't match any
    pub fn parse(value: &str) -> BonusTarget
    {
        match value
        {
            "attack" => BonusTarget::Attack,
            "defense" => BonusTarget::Defense,
            "stamina_cost_reduction" => BonusTarget::StaminaCostReduction,
            "mana_cost_reduction" => BonusTarget::ManaCostReduction,
            "speed" => BonusTarget::Speed,
            "health_regeneration_rate" => BonusTarget::HealthRegenerationRate,
            "mana_regeneration_rate" => BonusTarget::ManaRegenerationRate,
            "stamina_regeneration_rate" => BonusTarget::StaminaRegenerationRate,
            _ => BonusTarget::None,
        }
    }

    pub fn as_str(&self) -> &'static str
    {
        match self
        {
            BonusTarget::Attack => "attack",
            BonusTarget::Defense => "defense",
            BonusTarget::StaminaCostReduction => "stamina_cost_reduction",
            BonusTarget::ManaCostReduction => "mana_cost_reduction",
            BonusTarget::HealthRegenerationRate => "health_regeneration_rate",
            BonusTarget::ManaRegenerationRate => "mana_regeneration_rate",
            BonusTarget::StaminaRegenerationRate => "stamina_regeneration_rate",
            BonusTarget::Speed => "speed",
            BonusTarget::None => "none",
        }
    }
}

impl std::fmt::Display for BonusTarget
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    {
        f.write_str(self.as_str())
    }
}

// lets csv definitions deserialize straight into the enum, unknown values become None
impl<'de> serde::Deserialize<'de> for BonusTarget
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error>
    {
        let value = String::deserialize(deserializer)?;
        Ok(BonusTarget::parse(&value))
    }
}

impl Skill
{
    fn parse_skill_value(value: &str) -> SkillCostAndPoints
    {
        let parts: Vec<&str> = value.split('|').collect();
        let points: u16 = parts[0].parse().unwrap();
        let costs: Vec<&str> = parts[1].split('/').collect();
        let first_rank_cost: u16 = costs[0].parse().unwrap();
        let second_rank_cost: u16 = costs[1].parse().unwrap();
        SkillCostAndPoints { points, first_rank_cost, second_rank_cost }
    }

    pub fn get_skill_cost_and_points(&self, profession_name: &str) -> Option<&SkillCostAndPoints>
    {
        self.profession_costs.get(profession_name)
    }

    pub fn get_skill_cost_and_points_by_id(&self, profession_id: u8) -> Option<&SkillCostAndPoints>
    {
        self.profession_costs_by_id.get(profession_id as usize)
    }
}

impl Definition for Skill
{
    fn fill_details(&mut self)
    {
        self.profession_costs = HashMap::from([
            ("Initiate".to_string(), Self::parse_skill_value(&self.initiate)),
            ("Tank".to_string(), Self::parse_skill_value(&self.tank)),
            ("Warrior".to_string(), Self::parse_skill_value(&self.warrior)),
            ("Mage".to_string(), Self::parse_skill_value(&self.mage)),
        ]);
        self.profession_costs_by_id = vec![
            Self::parse_skill_value(&self.initiate),
            Self::parse_skill_value(&self.tank),
            Self::parse_skill_value(&self.warrior),
            Self::parse_skill_value(&self.mage),
        ];
    }
}
