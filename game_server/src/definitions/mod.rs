pub mod character_progression;
pub mod mob_progression;
pub mod definition_versions;
pub mod definitions_container;
pub mod props_data;
pub mod main_paths;
pub mod items;
pub mod card;
pub mod mobs_data;
pub mod buffs_data;
pub mod equipment;
pub mod tower_difficulty;
pub mod skills;
pub mod professions;
pub mod stat_bonuses;
pub mod stat_gains;
pub mod realms;
pub mod armor_types;
pub mod attribute_tiers;
pub mod damage_table;


pub trait Definition 
{
    fn fill_details(&mut self)
    {

    }
}