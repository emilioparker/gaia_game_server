use std::collections::HashMap;

use crate::definitions::skills::{Skill, SkillAffinity};
use crate::definitions::definitions_container::Definitions;
use crate::definitions::skills::BonusTarget;
use crate::hero::hero_equipment_inventory::EquipmentItem;
use crate::hero::hero_skill_inventory::SkillData;


pub mod attack;
pub mod attack_result;

pub struct Stats
{
    pub strength : u16,
    pub vitality : u16,
    pub agility : u16,
    pub will : u16,
}

pub struct StatBonuses
{
    pub strength : i16,
    pub vitality : i16,
    pub agility : i16,
    pub will : i16,
}

pub trait AbilityUser
{
    fn get_mana(&self) -> u16;
    fn get_max_mana(&self, definition: &Definitions) -> u16;

    // fn get_intelligence(&self) -> u16;
    // fn get_max_intelligence(&self, definition: &Definitions) -> u16;

    fn get_stamina(&self) -> u16;
    fn get_max_stamina(&self, definition: &Definitions) -> u16;

    fn get_hp(&self) -> u16;
    fn get_max_hp(&self, definition: &Definitions) -> u16;

    fn get_health(&self) -> u16;

    fn update_health(&mut self, new_health : u16, definition: &Definitions);

    fn get_stats(&self, definition: &Definitions) -> Stats;

    fn get_armor_type(&self, definition: &Definitions) -> String;

    fn get_profession(&self) -> u8;

    fn get_skills(&self) -> &[SkillData];

    fn get_equipment_inventory(&self) -> &[EquipmentItem];

    fn update_regenerated_stats(&mut self, definitions: &Definitions, current_time_in_seconds : u32);

    fn substract_equipment_defense_cost(&mut self, current_time_in_seconds : u32, definitions: &Definitions, skills_summary: &HashMap<String, (BonusTarget, u16)>);
    fn substract_card_attack_cost(&mut self, card_id : u32, current_time_in_seconds : u32, definitions: &Definitions, skills_summary: &HashMap<String, (BonusTarget, u16)>);
    fn substract_equipment_attack_cost(&mut self, current_time_in_seconds : u32, definitions: &Definitions, skills_summary: &HashMap<String, (BonusTarget, u16)>);
    // fn check_attack_cost(&mut self, current_time_in_seconds : u32, definitions: &Definitions ,skills_summary: &HashMap<String, (BonusTarget, u16)>) -> bool;

    fn get_offensive_bonus(&self, card_id : u32, stat_bonuses : StatBonuses, definition: &Definitions) -> i16
    {
        let (card_strenght_factor, card_vitality_factor, card_agility_factor, card_will_factor) = definition.cards
            .get(card_id as usize)
            .map_or((0f32, 0f32, 0f32, 0f32), |d| (d.strength_stat, d.vitality_stat, d.agility_stat, d.will_stat));

        let mut total_bonus = 0i16;

        if card_strenght_factor > 0.01f32
        {
            let contribution = (stat_bonuses.strength as f32 * card_strenght_factor).round() as i16;
            total_bonus += contribution;
        }
        if card_vitality_factor > 0.01f32
        {
            let contribution = (stat_bonuses.vitality as f32 * card_vitality_factor).round() as i16;
            total_bonus += contribution;
        }
        if card_agility_factor > 0.01f32
        {
            let contribution = (stat_bonuses.agility as f32 * card_agility_factor).round() as i16;
            total_bonus += contribution;
        }
        if card_will_factor > 0.01f32
        {
            let contribution = (stat_bonuses.will as f32 * card_will_factor).round() as i16;
            total_bonus += contribution;
        }

        total_bonus
    }

    
    #[deprecated(note="use the version that receives a skill summary, it is a huge hashmap but it is better")]
    fn get_skill_bonus(&self, bonus_target: BonusTarget, skill_list : &[SkillAffinity], definition: &Definitions) -> u16
    {
        let profession = self.get_profession();
        let mut total_points = 0u16;

        for skill_data in self.get_skills()
        {
            let Some(skill_definition) = definition.skills_by_id.get(skill_data.id as usize) else { continue; };

            let Some(skill) = skill_list.iter().find(|cs| cs.name == skill_definition.name) else { continue; };

            if skill_definition.bonus_target != bonus_target { continue;}

            let points = skill_definition.get_skill_cost_and_points_by_id(profession).map_or(0, |c| c.points);
            let contribution = (points as f32 * skill.weight * skill_data.rank as f32).round() as u16;
            total_points += contribution;
        }

        total_points
    }

    fn get_skill_summary(&self, definition: &Definitions) -> HashMap<String, (BonusTarget, u16)>
    {
        let mut summary = HashMap::new();

        let profession = self.get_profession();
        for skill_data in self.get_skills()
        {
            let Some(skill_definition) = definition.skills_by_id.get(skill_data.id as usize) else { continue; };
            let points = skill_definition.get_skill_cost_and_points_by_id(profession).map_or(0, |c| c.points);
            let contribution = points * skill_data.rank as u16;
            summary.insert(skill_definition.name.to_owned(), (skill_definition.bonus_target, contribution));
        }

        summary
    }

    fn get_skill_bonus_for_card(&self, card_id : u32, bonus_target : BonusTarget, definition: &Definitions, summary: &HashMap<String, (BonusTarget, u16)>) -> u16
    {
        let card_skill_list = definition.cards
            .get(card_id as usize)
            .map_or(&[] as &[SkillAffinity], |d| d.skill_list.as_slice());

        let mut total_points = 0u16;
        for card_skill in card_skill_list
        {
            let Some(skill_data) = summary.get(&card_skill.name) else {continue};
            if skill_data.0 != bonus_target { continue;}

            total_points += (skill_data.1 as f32 * card_skill.weight).round() as u16;
        }

        total_points
    }

    fn get_skill_bonus_for_equipment(&self, bonus_target: BonusTarget, definition: &Definitions, summary: &HashMap<String, (BonusTarget, u16)>) -> u16
    {
        let mut total_points = 0u16;

        for equipment_item in self.get_equipment_inventory()
        {
            if equipment_item.slot == 0
            {
                continue;
            }

            let Some(equipment_definition) = definition.equipment.get(equipment_item.equipment_definition_id as usize) else { continue; };

            for equipment_skill in &equipment_definition.skill_list
            {
                let Some(skill_data) = summary.get(&equipment_skill.name) else {continue};
                if skill_data.0 != bonus_target { continue;}
                total_points += (skill_data.1 as f32 * equipment_skill.weight).round() as u16;
            }
        }

        total_points
    }

    // Podrias llegar a pensar, por que no solo usar la lista de skills, bueno, es por que los puntos no viene del rango del skill, es mas. Ese skill no esta en la lista de skills
    // aunque seria chivo que el arma tuviera sus skills y se pudiera upgradear
    // podria tener una afinidad al fuego y mejorarla y aumentar el ataque... 
    fn get_equipment_bonus(&self, bonus_target: BonusTarget, definition: &Definitions) ->  u16
    {
        let mut total_bonus = 0u16;

        for equipment_item in self.get_equipment_inventory()
        {
            if equipment_item.slot == 0
            {
                continue;
            }

            let Some(equipment_definition) = definition.equipment.get(equipment_item.equipment_definition_id as usize) else { continue; };

            if equipment_definition.bonus_target == bonus_target
            {
                total_bonus += equipment_definition.bonus as u16;
            }
        }

        total_bonus
    }
}