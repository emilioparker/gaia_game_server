
use rand::rngs::StdRng;

use crate::ability_user::attack_result::BLOCKED_ATTACK_RESULT;
use crate::ability_user::attack_result::INVALID_ATTACK_RESULT;
use crate::ability_user::attack_result::MISSED_ATTACK_RESULT;
use crate::ability_user::attack_result::NORMAL_ATTACK_RESULT;
use crate::ability_user::AbilityUser;
use crate::ability_user::StatBonuses;
use crate::buffs::buff::BuffUser;
use crate::buffs::buff::BUFF_DEFENSE;
use crate::buffs::buff::BUFF_STRENGTH;
use crate::definitions::damage_table;
use crate::definitions::equipment::BonusType;
use crate::hero::hero_command::HeroCommand;
use crate::definitions::definitions_container::Definitions;
use crate::map::map_entity::MapCommand;
use crate::mob::mob_command::MobCommand;
use crate::tower::TowerCommand;

pub fn attack<T:AbilityUser+BuffUser, S:AbilityUser+BuffUser>(
    definitions : &Definitions,
    card_id:u32,
    current_time_in_seconds: u32,
    missed:u8,
    attacker: &mut T,
    target : &mut S) -> u8
{
    let valid_attack = attacker.check_attack_cost(card_id, current_time_in_seconds, definitions);

    if !valid_attack
    {
        return INVALID_ATTACK_RESULT;
    }

    // first we roll
    let attack_roll = roll_d100();

    let stats = attacker.get_stats(definitions);
    let get_stat_bonus = |stat : u16| definitions.stat_bonus_table.get(stat as usize).map_or(0, |b| b.bonus);
    let stat_bonuses = StatBonuses
    {
        strength : get_stat_bonus(stats.strength),
        vitality : get_stat_bonus(stats.vitality),
        agility : get_stat_bonus(stats.agility),
        will : get_stat_bonus(stats.will),
    };

    if missed == 1
    {
        return MISSED_ATTACK_RESULT;
    }

    attacker.use_buffs(vec![BUFF_STRENGTH], definitions);
    attacker.substract_attack_cost(card_id, current_time_in_seconds, definitions);
    let offensive_bonus = attacker.get_offensive_bonus(card_id, stat_bonuses, definitions);
    let card_skill_bonus_total = attacker.get_skill_bonus_for_card(card_id, definitions);
    let equipment_attacker_bonus = attacker.get_equipment_bonus(BonusType::ATTACK.to_owned(), definitions);
    let equipment_skill_attacker_bonus = attacker.get_skill_bonus_for_equipment(BonusType::ATTACK.to_owned(), definitions);
    let attack = attack_roll + offensive_bonus as i32 + card_skill_bonus_total as i32 + equipment_attacker_bonus as i32 + equipment_skill_attacker_bonus as i32;

    target.use_buffs(vec![BUFF_DEFENSE], definitions);
    target.substract_defense_cost(card_id, current_time_in_seconds, definitions);
    let target_stats = target.get_stats(definitions);
    let defensive_bonus = get_stat_bonus(target_stats.agility);
    let equipment_defensive_bonus = target.get_equipment_bonus(BonusType::DEFENSE.to_owned(),definitions);
    let equipment_skill_defensive_bonus = target.get_skill_bonus_for_equipment(BonusType::DEFENSE.to_owned(), definitions);
    let defense = defensive_bonus + equipment_defensive_bonus as i16 + equipment_skill_defensive_bonus as i16;



    let attack_result = (attack - defense as i32).max(0) as i16;

    // now we check the weapon vs armor table.

    let card_data = definitions.cards.get(card_id as usize).unwrap();
    // we need the defender armor type
    let armor_type = target.get_armor_type( definitions);
    let damage_result = damage_table::get_damage(&definitions.damage_table, attack_result, &card_data.damage_type, &armor_type).unwrap_or((0, 'A'));
    let damage_value = damage_result.0;

    if damage_value <= 0
    {
        return BLOCKED_ATTACK_RESULT;
    }

    let health = target.get_health();
    let updated_health = health.saturating_sub(damage_value as u16);
    target.update_health(updated_health, definitions);

    if health == updated_health
    {
        return BLOCKED_ATTACK_RESULT;
    }
    else
    {
        if let Some(skill) = definitions.cards.get(card_id as usize)
        {
            let mut random_generator = <StdRng as rand::SeedableRng>::from_entropy();
            let x =  rand::Rng::gen::<f32>(&mut random_generator);
            if x <= skill.effect_probability
            {
                if let Some(skill_def) = definitions.buffs.get(&skill.buff)
                {
                    target.add_buff(skill_def.code, current_time_in_seconds + 10, definitions);
                }
            }
        }

        return NORMAL_ATTACK_RESULT;
    }
}

pub fn roll_d100() -> i32
{
    let mut random_generator = <StdRng as rand::SeedableRng>::from_entropy();
    let first_roll = rand::Rng::gen_range(&mut random_generator, 1..=100u32) as i32;
    let mut total = first_roll;

    if first_roll >= 96
    {
        loop
        {
            let roll = rand::Rng::gen_range(&mut random_generator, 1..=100u32) as i32;
            total += roll;

            if roll < 96
            {
                break;
            }
        }
    }
    else if first_roll <= 5
    {
        loop
        {
            let roll = rand::Rng::gen_range(&mut random_generator, 1..=100u32) as i32;
            total -= roll;

            if roll > 5
            {
                break;
            }
        }
    }

    total
}

pub fn heal<T:AbilityUser+BuffUser, S:AbilityUser+BuffUser>(
    definitions : &Definitions,
    _card_id:u32,
    _current_time_in_seconds: u32,
    _caster: &mut T,
    target : &mut S) -> u8
{
    target.update_health(100, definitions);
    return NORMAL_ATTACK_RESULT;
}

// pub fn add_rewards_to_character_entity(
//     player_entity : &mut CharacterEntity, 
//     reward : InventoryItem,
//     definitions : &Definitions,
//     players_rewards_summary : &mut Vec<CharacterReward>,
//     players_summary : &mut Vec<CharacterEntity>)
// {
//     player_entity.add_xp_mob_defeated(definitions);
//     player_entity.add_inventory_item(reward.clone());
//     player_entity.version += 1;
//     // we should also give the player the reward
//     let reward = CharacterReward 
//     {
//         player_id: player_entity.character_id,
//         item_id: reward.item_id,
//         amount: reward.amount,
//         inventory_hash : player_entity.inventory_version
//     };

//     cli_log::info!("reward {:?}", reward);

//     players_rewards_summary.push(reward);
//     players_summary.push(player_entity.clone());
// }


pub fn get_tile_commands_to_execute(current_time : u64, delayed_tile_commands_guard : &mut Vec<(u64, MapCommand)>) -> Vec<MapCommand>
{
    let mut items_to_execute = Vec::<MapCommand>::new();
    // let current_time = time.load(std::sync::atomic::Ordering::Relaxed);

    delayed_tile_commands_guard.retain(|b| 
    {
        let should_execute = b.0 <= current_time;
        // cli_log::info!("checking delayed action {} task_time {} current_time {current_time}", should_execute, b.0);
        if should_execute
        {
            items_to_execute.push(b.1.clone());
        }

        !should_execute // we keep items that we didn't execute
    });

    items_to_execute
}

pub fn get_mob_commands_to_execute(current_time : u64, delayed_mob_commands_guard : &mut Vec<(u64, MobCommand)>) -> Vec<MobCommand>
{
    let mut items_to_execute = Vec::<MobCommand>::new();
    // let current_time = time.load(std::sync::atomic::Ordering::Relaxed);

    delayed_mob_commands_guard.retain(|b| 
        {
        let should_execute = b.0 <= current_time;
        // cli_log::info!("checking delayed action {} task_time {} current_time {current_time}", should_execute, b.0);
        if should_execute
        {
            items_to_execute.push(b.1.clone());
        }

        !should_execute // we keep items that we didn't execute
    });

    items_to_execute
}

pub fn get_tower_commands_to_execute(current_time : u64, delayed_tower_commands_guard : &mut Vec<(u64, TowerCommand)>) -> Vec<TowerCommand>
{
    let mut items_to_execute = Vec::<TowerCommand>::new();
    // let current_time = time.load(std::sync::atomic::Ordering::Relaxed);

    delayed_tower_commands_guard.retain(|b| 
        {
        let should_execute = b.0 <= current_time;
        // cli_log::info!("checking delayed action {} task_time {} current_time {current_time}", should_execute, b.0);
        if should_execute
        {
            items_to_execute.push(b.1.clone());
        }

        !should_execute // we keep items that we didn't execute
    });

    items_to_execute
}


pub fn get_player_commands_to_execute(current_time : u64, delayed_player_commands_guards : &mut Vec<(u64, HeroCommand)>) -> Vec<HeroCommand>
{
    let mut player_commands_to_execute = Vec::<HeroCommand>::new();

    // cli_log::info!("checking delayed plaeyr commands {}" , delayed_commands_lock.len());
    delayed_player_commands_guards.retain(|b| 
    {
        let should_execute = b.0 <= current_time;
        // cli_log::info!("checking delayed player action {} task_time {} current_time {current_time}", should_execute, b.0);
        if should_execute
        {
            player_commands_to_execute.push(b.1.clone());
        }

        !should_execute // we keep items that we didn't execute
    });

    player_commands_to_execute
}
