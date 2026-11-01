
use rand::rngs::StdRng;

use crate::ability_user::attack_result::NORMAL_ATTACK_RESULT;
use crate::ability_user::AbilityUser;
use crate::buffs::buff::BuffUser;
use crate::hero::hero_command::HeroCommand;
use crate::definitions::definitions_container::Definitions;
use crate::map::map_entity::MapCommand;
use crate::mob::mob_command::MobCommand;
use crate::tower::TowerCommand;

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
