
use std::fmt;
use std::fmt::Write;

use rand::rngs::StdRng;

use crate::ability_user::attack_result::BLOCKED_ATTACK_RESULT;
use crate::ability_user::attack_result::CRITICAL_ATTACK_RESULT;
use crate::ability_user::attack_result::NOT_ENOUGH_MANA_ATTACK_RESULT;
use crate::ability_user::attack_result::NOT_ENOUGH_STAMINA_ATTACK_RESULT;
use crate::ability_user::attack_result::MISSED_ATTACK_RESULT;
use crate::ability_user::attack_result::NORMAL_ATTACK_RESULT;
use crate::ability_user::AbilityUser;
use crate::ability_user::Cost;
use crate::ability_user::StatBonuses;
use crate::buffs::buff::BuffUser;
use crate::buffs::buff::BUFF_DEFENSE;
use crate::buffs::buff::BUFF_STRENGTH;
use crate::definitions::skills::SkillAffinity;
use crate::definitions::damage_table;
use crate::definitions::skills::BonusTarget;
use crate::definitions::definitions_container::Definitions;

use super::utils::roll_d100;

#[derive(Debug, Default, Clone)]
pub struct BattleReport
{
    // inputs
    pub card_id : u32,
    pub current_time_in_seconds : u32,
    pub missed : u8,

    // attacker resources (after regeneration, before paying the attack)
    pub attacker_mana_before : u16,
    pub attacker_stamina_before : u16,
    pub card_cost : Cost,
    pub equipment_cost : Cost,

    // attacker
    pub attacker_strength : u16,
    pub attacker_vitality : u16,
    pub attacker_agility : u16,
    pub attacker_will : u16,
    pub strength_bonus : i16,
    pub vitality_bonus : i16,
    pub agility_bonus : i16,
    pub will_bonus : i16,
    pub attack_roll : i32,
    pub offensive_bonus : i16,
    pub card_skill_bonus : u16,
    pub equipment_attack_bonus : u16,
    pub equipment_skill_attack_bonus : u16,
    pub attack_total : i32,

    // equipped items as (equipment_definition_id, slot)
    pub attacker_equipment : Vec<(u16, u8)>,
    pub target_equipment : Vec<(u16, u8)>,

    // defender
    pub target_agility : u16,
    pub defensive_bonus : i16,
    pub equipment_defense_bonus : u16,
    pub equipment_skill_defense_bonus : u16,
    pub defense_total : i16,

    // damage
    pub attack_result : i16,
    pub damage_type : String,
    pub armor_type : String,
    pub damage_value : u16,
    pub damage_code : char,
    pub health_before : u16,
    pub health_after : u16,

    // effect
    pub buff_roll : Option<f32>,
    pub buff_applied : Option<u8>,

    pub result : u8,
}

pub fn result_name(result : u8) -> &'static str
{
    match result
    {
        NORMAL_ATTACK_RESULT => "NORMAL",
        BLOCKED_ATTACK_RESULT => "BLOCKED",
        MISSED_ATTACK_RESULT => "MISSED",
        CRITICAL_ATTACK_RESULT => "CRITICAL",
        INVALID_ATTACK_RESULT => "INVALID",
        _ => "UNKNOWN",
    }
}

impl BattleReport
{
    pub fn print_report(&self, definitions : &Definitions) -> String
    {
        let mut out = String::new();
        // writing to a String never fails
        let _ = self.write_report(&mut out, definitions);
        out
    }

    fn write_report(&self, f : &mut String, definitions : &Definitions) -> fmt::Result
    {
        let card = definitions.cards.get(self.card_id as usize);
        let card_name = card.map_or("<unknown card>", |c| c.name.as_str());

        writeln!(f, "=== Battle report: {} (card {}, t={}) ===", card_name, self.card_id, self.current_time_in_seconds)?;
        writeln!(f, "Result : {}", result_name(self.result))?;

        if let Some(card) = card
        {
            writeln!(f, "Card   : type {} | damage {} | weapon '{}' | target {}",
                card.card_type, card.damage_type, card.required_weapon_type, card.target_type)?;
            writeln!(f, "         cost mana {} stamina {} | cooldown {} | range {} | hits {}",
                card.mana_cost, card.stamina_cost, card.cooldown, card.hit_range, card.hits)?;
            writeln!(f, "         stat factors str {} vit {} agi {} will {}",
                card.strength_stat, card.vitality_stat, card.agility_stat, card.will_stat)?;
            writeln!(f, "         skills [{}] | buff '{}' ({:.0}%)",
                format_skills(&card.skill_list), card.buff, card.effect_probability * 100f32)?;
        }

        writeln!(f, "Cost   : mana {} stamina {} health {} (card) + mana {} stamina {} health {} (equip) = mana {} stamina {} health {}",
            self.card_cost.mana_cost, self.card_cost.stamina_cost, self.card_cost.health_cost,
            self.equipment_cost.mana_cost, self.equipment_cost.stamina_cost, self.equipment_cost.health_cost,
            self.card_cost.mana_cost + self.equipment_cost.mana_cost,
            self.card_cost.stamina_cost + self.equipment_cost.stamina_cost,
            self.card_cost.health_cost + self.equipment_cost.health_cost)?;
        writeln!(f, "         attacker before: mana {} stamina {}", self.attacker_mana_before, self.attacker_stamina_before)?;

        if self.result == NOT_ENOUGH_MANA_ATTACK_RESULT
        {
            return writeln!(f, "Attack mana cost could not be paid");
        }

        if self.result == NOT_ENOUGH_STAMINA_ATTACK_RESULT
        {
            return writeln!(f, "Attack stamina cost could not be paid");
        }

        writeln!(f, "Stats  : str {} ({:+}) vit {} ({:+}) agi {} ({:+}) will {} ({:+})",
            self.attacker_strength, self.strength_bonus,
            self.attacker_vitality, self.vitality_bonus,
            self.attacker_agility, self.agility_bonus,
            self.attacker_will, self.will_bonus)?;

        if self.result == MISSED_ATTACK_RESULT
        {
            return writeln!(f, "Roll   : {} (missed)", self.attack_roll);
        }

        writeln!(f, "Attack : roll {} + offensive {} + card skill {} + equip {} + equip skill {} = {}",
            self.attack_roll, self.offensive_bonus, self.card_skill_bonus,
            self.equipment_attack_bonus, self.equipment_skill_attack_bonus, self.attack_total)?;

        // mirrors AbilityUser::get_offensive_bonus
        if let Some(card) = card
        {
            let parts = [
                ("str", self.strength_bonus, card.strength_stat),
                ("vit", self.vitality_bonus, card.vitality_stat),
                ("agi", self.agility_bonus, card.agility_stat),
                ("will", self.will_bonus, card.will_stat),
            ];
            let details : Vec<String> = parts.iter()
                .filter(|(_, _, factor)| *factor > 0.01f32)
                .map(|(name, bonus, factor)|
                {
                    let contribution = (*bonus as f32 * factor).round() as i16;
                    format!("{name} {bonus:+} x {factor} = {contribution:+}")
                })
                .collect();
            let details = if details.is_empty() { "no stat factors".to_owned() } else { details.join(", ") };
            writeln!(f, "         offensive: {} -> {}", details, self.offensive_bonus)?;
        }

        writeln!(f, "         attacker equipment:")?;
        write_equipment(f, &self.attacker_equipment, BonusTarget::Attack, definitions)?;

        writeln!(f, "Defense: agility {} ({:+}) + equip {} + equip skill {} = {}",
            self.target_agility, self.defensive_bonus,
            self.equipment_defense_bonus, self.equipment_skill_defense_bonus, self.defense_total)?;
        writeln!(f, "         target equipment:")?;
        write_equipment(f, &self.target_equipment, BonusTarget::Defense, definitions)?;

        writeln!(f, "Net    : {} | damage type '{}' vs armor '{}' -> {} ({})",
            self.attack_result, self.damage_type, self.armor_type, self.damage_value, self.damage_code)?;

        if self.damage_value == 0
        {
            return Ok(());
        }

        writeln!(f, "Health : {} -> {}", self.health_before, self.health_after)?;

        match (self.buff_roll, self.buff_applied)
        {
            (Some(roll), Some(buff)) => writeln!(f, "Effect : roll {roll:.2}, buff applied: {buff}"),
            (Some(roll), None) => writeln!(f, "Effect : roll {roll:.2}, buff applied: none"),
            _ => Ok(()),
        }
    }
}

fn format_skills(skill_list : &[SkillAffinity]) -> String
{
    skill_list.iter()
        .map(|s| format!("{}:{}", s.name, s.weight))
        .collect::<Vec<_>>()
        .join(", ")
}

// equipment is listed as (equipment_definition_id, slot); only items whose bonus type
// matches the one being used contribute to the roll
fn write_equipment(f : &mut String, equipment : &[(u16, u8)], bonus_target : BonusTarget, definitions : &Definitions) -> fmt::Result
{
    if equipment.is_empty()
    {
        return writeln!(f, "           none equipped");
    }

    for (definition_id, slot) in equipment
    {
        match definitions.equipment.get(*definition_id as usize)
        {
            Some(e) =>
            {
                let marker = if e.bonus_target == bonus_target { "*" } else { " " };
                writeln!(f, "         {marker} [slot {slot}] {} ({}, armor {}) bonus {} +{} | skills [{}]",
                    e.name, e.equipment_type, e.armor_type, e.bonus_target, e.bonus, format_skills(&e.skill_list))?;
            }
            None => writeln!(f, "           [slot {slot}] <unknown equipment {definition_id}>")?,
        }
    }

    Ok(())
}

pub fn attack<T:AbilityUser+BuffUser, S:AbilityUser+BuffUser>(
    definitions : &Definitions,
    card_id:u32,
    current_time_in_seconds: u32,
    missed:u8,
    attacker: &mut T,
    target : &mut S) -> BattleReport
{
    let report = resolve_attack(definitions, card_id, current_time_in_seconds, missed, attacker, target);
    cli_log::info!("{}", report.print_report(definitions));
    report
}

fn resolve_attack<T:AbilityUser+BuffUser, S:AbilityUser+BuffUser>(
    definitions : &Definitions,
    card_id:u32,
    current_time_in_seconds: u32,
    missed:u8,
    attacker: &mut T,
    target : &mut S) -> BattleReport
{
    let mut report = BattleReport
    {
        card_id,
        current_time_in_seconds,
        missed,
        attacker_equipment : equipped_items(attacker),
        target_equipment : equipped_items(target),
        ..Default::default()
    };

    let attacker_skills_summary = attacker.get_skill_summary(definitions);
    attacker.update_regenerated_stats(definitions, current_time_in_seconds, &attacker_skills_summary);

    let card_cost = attacker.get_card_attack_cost(card_id,  definitions, &attacker_skills_summary);
    let equipment_cost = attacker.get_all_equipment_cost(BonusTarget::Attack, definitions, &attacker_skills_summary);
    report.attacker_mana_before = attacker.get_mana();
    report.attacker_stamina_before = attacker.get_stamina();
    report.card_cost = card_cost;
    report.equipment_cost = equipment_cost;

    let enough_mana = attacker.get_mana() >= (card_cost.mana_cost + equipment_cost.mana_cost);
    let enough_stamina = attacker.get_stamina() >= (card_cost.stamina_cost + equipment_cost.stamina_cost);
    if !enough_mana
    {
        report.result = NOT_ENOUGH_MANA_ATTACK_RESULT;
        return report;
    }

    if !enough_stamina
    {
        report.result = NOT_ENOUGH_STAMINA_ATTACK_RESULT;
        return report;
    }

    let target_skills_summary = target.get_skill_summary(definitions);
    target.update_regenerated_stats(definitions, current_time_in_seconds, &target_skills_summary);

    // first we roll
    let attack_roll = roll_d100();
    report.attack_roll = attack_roll;

    let stats = attacker.get_stats(definitions);
    let get_stat_bonus = |stat : u16| definitions.stat_bonus_table.get(stat as usize).map_or(0, |b| b.bonus);
    let stat_bonuses = StatBonuses
    {
        strength : get_stat_bonus(stats.strength),
        vitality : get_stat_bonus(stats.vitality),
        agility : get_stat_bonus(stats.agility),
        will : get_stat_bonus(stats.will),
    };
    report.attacker_strength = stats.strength;
    report.attacker_vitality = stats.vitality;
    report.attacker_agility = stats.agility;
    report.attacker_will = stats.will;
    report.strength_bonus = stat_bonuses.strength;
    report.vitality_bonus = stat_bonuses.vitality;
    report.agility_bonus = stat_bonuses.agility;
    report.will_bonus = stat_bonuses.will;

    if missed == 1
    {
        report.result = MISSED_ATTACK_RESULT;
        return report;
    }

    attacker.use_buffs(vec![BUFF_STRENGTH], definitions);
    let offensive_bonus = attacker.get_offensive_bonus(card_id, stat_bonuses, definitions);

    let card_skill_attack_bonus_total = attacker.get_skill_bonus_for_card(card_id, BonusTarget::Attack, definitions, &attacker_skills_summary);
    let equipment_attacker_bonus = attacker.get_equipment_bonus(BonusTarget::Attack, definitions);
    let equipment_skill_attacker_bonus = attacker.get_skill_bonus_for_equipment(BonusTarget::Attack, definitions, &attacker_skills_summary);
    let attack = attack_roll + offensive_bonus as i32 + card_skill_attack_bonus_total as i32 + equipment_attacker_bonus as i32 + equipment_skill_attacker_bonus as i32;
    report.offensive_bonus = offensive_bonus;
    report.card_skill_bonus = card_skill_attack_bonus_total;
    report.equipment_attack_bonus = equipment_attacker_bonus;
    report.equipment_skill_attack_bonus = equipment_skill_attacker_bonus;
    report.attack_total = attack;

    target.use_buffs(vec![BUFF_DEFENSE], definitions);


    let cost = target.get_all_equipment_cost(BonusTarget::Defense, definitions, &target_skills_summary);
    target.subtract_defense_cost(cost);

    let target_stats = target.get_stats(definitions);
    let defensive_bonus = get_stat_bonus(target_stats.agility);
    let equipment_defensive_bonus = target.get_equipment_bonus(BonusTarget::Defense,definitions);
    let equipment_skill_defensive_bonus = target.get_skill_bonus_for_equipment(BonusTarget::Defense, definitions, &target_skills_summary);
    let defense = defensive_bonus + equipment_defensive_bonus as i16 + equipment_skill_defensive_bonus as i16;
    report.target_agility = target_stats.agility;
    report.defensive_bonus = defensive_bonus;
    report.equipment_defense_bonus = equipment_defensive_bonus;
    report.equipment_skill_defense_bonus = equipment_skill_defensive_bonus;
    report.defense_total = defense;



    let attack_result = (attack - defense as i32).max(0) as i16;
    report.attack_result = attack_result;

    // now we check the weapon vs armor table.

    let card_data = definitions.cards.get(card_id as usize).unwrap();
    // we need the defender armor type
    let armor_type = target.get_armor_type( definitions);
    let damage_result = damage_table::get_damage(&definitions.damage_table, attack_result, &card_data.damage_type, &armor_type).unwrap_or((0, 'A'));
    let damage_value = damage_result.0;
    report.damage_type = card_data.damage_type.clone();
    report.armor_type = armor_type;
    report.damage_value = damage_value;
    report.damage_code = damage_result.1;

    if damage_value <= 0
    {
        report.result = BLOCKED_ATTACK_RESULT;
        return report;
    }

    let health = target.get_health();
    let updated_health = health.saturating_sub(damage_value as u16);
    target.update_health(updated_health, definitions);
    report.health_before = health;
    report.health_after = updated_health;

    if health == updated_health
    {
        report.result = BLOCKED_ATTACK_RESULT;
        return report;
    }
    else
    {
        if let Some(skill) = definitions.cards.get(card_id as usize)
        {
            let mut random_generator = <StdRng as rand::SeedableRng>::from_entropy();
            let x =  rand::Rng::gen::<f32>(&mut random_generator);
            report.buff_roll = Some(x);
            if x <= skill.effect_probability
            {
                if let Some(skill_def) = definitions.buffs.get(&skill.buff)
                {
                    target.add_buff(skill_def.code, current_time_in_seconds + 10, definitions);
                    report.buff_applied = Some(skill_def.code);
                }
            }
        }

        report.result = NORMAL_ATTACK_RESULT;
        return report;
    }
}

fn equipped_items<T:AbilityUser>(user : &T) -> Vec<(u16, u8)>
{
    user.get_equipment_inventory()
        .iter()
        .filter(|e| e.slot != 0)
        .map(|e| (e.equipment_definition_id, e.slot))
        .collect()
}
