use crate::{definitions::definitions_container::Definitions, map::tetrahedron_id::TetrahedronId};
use super::hero_entity::HeroEntity;
use crate::mob::mob_entity::MobEntity;

fn make_definitions() -> crate::definitions::definitions_container::Definitions
{
    use crate::definitions::card::Card;
    use crate::definitions::stat_bonuses::StatBonus;
    use crate::definitions::realms::Realm;
    use crate::definitions::skills::Skill;
    use crate::definitions::buffs_data::BuffData;
    use crate::definitions::character_progression::CharacterProgression;
    use crate::definitions::mob_progression::MobProgression;
    use crate::definitions::mobs_data::MobData;
    use crate::definitions::professions::Profession;
    use crate::definitions::items::Item;
    use crate::definitions::equipment::Equipment;
    use crate::definitions::main_paths::MapPath;
    use crate::definitions::tower_difficulty::TowerDifficulty;
    use crate::definitions::stat_gains::StatGain;
    use crate::definitions::props_data::PropData;
    use crate::definitions::definitions_container::Definitions;
    use crate::definitions::Definition;
    use std::collections::HashMap;

    fn load_csv<T: serde::de::DeserializeOwned + Definition>(path: &str) -> Vec<T>
    {
        println!("decoding {path}");
        let mut rdr = csv::Reader::from_path(path).unwrap();
        let mut data = Vec::new();
        for result in rdr.deserialize()
        {
            let mut record: T = result.unwrap();
            record.fill_details();
            data.push(record);
        }
        data
    }

    let cards                = load_csv::<Card>               ("definitions/cards.csv");
    let stat_bonus_table     = load_csv::<StatBonus>           ("definitions/stat_bonuses.csv");
    let realms               = load_csv::<Realm>              ("definitions/realms.csv");
    let character_progression= load_csv::<CharacterProgression>("definitions/character_progression.csv");
    let mob_progression      = load_csv::<MobProgression>     ("definitions/mob_progression.csv");
    let mobs                 = load_csv::<MobData>            ("definitions/mobs.csv");
    let buffs_by_code        = load_csv::<BuffData>           ("definitions/buffs.csv");
    let mut equipment        = load_csv::<Equipment>          ("definitions/equipment.csv");
    // equipment.csv has no armor with armor_type "at1" yet; add one so test heroes can wear it.
    equipment.push(Equipment
    {
        id: equipment.len() as u32,
        name: "test_armor_at1".to_owned(),
        equipment_type: "armor".to_owned(),
        slot: 1,
        armor_type: "at1".to_owned(),
        card_name: "none".to_owned(),
        bonus_target: crate::definitions::skills::BonusTarget::None,
        bonus: 0,
        skills: String::new(),
        skill_list: Vec::new(),
        mana_cost: 0,
        stamina_cost: 0,
        hp_cost: 0,
        hit_range_factor: 0.0,
        weight: 0,
        store_location: "test".to_owned(),
        store_cost: 0,
    });
    let skills_by_id         = load_csv::<Skill>              ("definitions/skills.csv");
    let professions_vec      = load_csv::<Profession>         ("definitions/professions.csv");
    let items                = load_csv::<Item>               ("definitions/items.csv");
    let stat_gains           = load_csv::<StatGain>           ("definitions/stat_gains.csv");
    let main_paths           = load_csv::<MapPath>            ("definitions/main_paths.csv");
    let towers_difficulty    = load_csv::<TowerDifficulty>    ("definitions/towers_difficulty.csv");
    let armor_types          = load_csv::<crate::definitions::armor_types::ArmorType>("definitions/armor_types.csv");
    let attribute_tiers      = load_csv::<crate::definitions::attribute_tiers::AttributeTier>("definitions/attribute_tiers.csv");
    let props                = load_csv::<PropData>            ("definitions/props.csv");
    let mut damage_table = std::collections::HashMap::new();
    for damage_type in crate::definitions::damage_table::DAMAGE_TYPES
    {
        let entries = load_csv::<crate::definitions::damage_table::DamageTableEntry>(&format!("definitions/damage_table_{damage_type}.csv"));
        damage_table.insert(damage_type.to_string(), entries);
    }

    let mut buffs = HashMap::new();
    for e in &buffs_by_code { buffs.insert(e.id.clone(), e.clone()); }

    let mut skills = HashMap::new();
    for e in &skills_by_id { skills.insert(e.name.clone(), e.clone()); }

    let mut professions = HashMap::new();
    for e in &professions_vec { professions.insert(e.profession.clone(), e.clone()); }

    let mut professions_by_id = vec![Profession::default(); professions_vec.len()];
    for e in professions_vec { professions_by_id[e.id.clone() as usize] = e.clone(); }

    let mut mob_progression_by_mob = vec![Vec::new(); mobs.len()];
    for e in &mob_progression { mob_progression_by_mob[e.mob as usize].push(e.clone()); }

    Definitions {
        regions_by_code: std::array::from_fn(|_| TetrahedronId::default()),
        regions_by_id: HashMap::new(),
        character_progression,
        mob_progression,
        mob_progression_by_mob,
        props,
        main_paths,
        towers_difficulty,
        items,
        cards,
        mobs,
        buffs,
        buffs_by_code,
        equipment,
        skills,
        skills_by_id,
        professions,
        professions_by_id,
        stat_bonus_table,
        stat_gains,
        realms,
        armor_types,
        attribute_tiers,
        damage_table,
    }
}

fn make_hero(strength: u16, vitality: u16, agility: u16, will: u16, definitions: &Definitions) -> HeroEntity
{
    let mut hero = HeroEntity
    {
        object_id: None,
        player_id: None,
        version: 1,
        hero_name: "test".to_owned(),
        hero_id: 0,
        faction: 0,
        profession: 0,
        realm: 0,
        action: 0,
        flags: 0,
        position: TetrahedronId::default(),
        second_position: TetrahedronId::default(),
        vertex_id: -1,
        path: [0; 6],
        time: 0,
        inventory: Vec::new(),
        card_inventory: Vec::new(),
        equipment_inventory: Vec::new(),
        skills: Vec::new(),
        inventory_version: 0,
        armor: 0,
        right_weapon: 0,
        left_weapon: 0,
        health: 0,
        mana: 0,
        stamina: 0,
        // intelligence: 0,
        level: 1,
        experience: 0,
        available_skill_points: 0,
        strength_stat: strength,
        vitality_stat: vitality,
        agility_stat: agility,
        will_stat: will,
        regeneration_time: 0,
        temporal_generated_health: 0f32,
        temporal_generated_mana: 0f32,
        temporal_generated_stamina: 0f32,
        buffs: Vec::new(),
        buffs_summary: [0; 5],
        card_id_generator: 0,
        equipment_id_generator: 0,
    };

    hero.max_stats(definitions);

    hero.armor = definitions.equipment.iter()
        .position(|e| e.armor_type == "at1")
        .expect("expected an equipment entry with armor_type \"at1\"") as u16;

    hero
}

fn make_mob(mob_definition_id: u16, level: u8, definitions: &Definitions) -> MobEntity
{
    let mut mob = MobEntity
    {
        mob_id: 1,
        mob_definition_id,
        level,
        version: 1,
        owner_id: 0,
        ownership_time: 0,
        start_position_id: TetrahedronId::default(),
        end_position_id: TetrahedronId::default(),
        path: [0; 6],
        time: 0,
        strength_stat: 0,
        vitality_stat: 0,
        agility_stat: 0,
        will_stat: 0,
        health: 0,
        buffs: Vec::new(),
        buffs_summary: [0; 5],
    };

    mob.init_stats(definitions);
    mob
}

#[test]
fn test_warrior_vs_mob()
{
    use crate::gameplay_service::battle::attack;

    let definitions = make_definitions();

    let warrior = definitions.professions.get("Warrior").unwrap();
    let (ws, wv, wa, ww) = (warrior.strength.init, warrior.vitality.init, warrior.agility.init, warrior.will.init);

    // mob 1 = enemy_1 (goblin), level 0
    let mut attacker = make_hero(ws, wv, wa, ww, &definitions);
    let mut mob = make_mob(1, 0, &definitions);

    let (initial_mana, initial_stamina) = (attacker.mana, attacker.stamina);

    println!("before: warrior(str:{ws} agi:{wa} mana:{initial_mana} stamina:{initial_stamina}) vs mob(hp:{})", mob.health);

    let report = attack(&definitions, 1, 0, 0, &mut attacker, &mut mob);
    let result = report.result;
    println!("{}", report.print_report(&definitions));

    println!("after: warrior(str:{ws} agi:{wa} mana:{}/{initial_mana} stamina:{}/{initial_stamina}) vs mob — result:{result} mob_hp:{}", attacker.mana, attacker.stamina, mob.health);
}

#[test]
fn test_warrior_vs_tank()
{
    use crate::gameplay_service::battle::attack;

    let definitions = make_definitions();

    let warrior = definitions.professions.get("Warrior").unwrap();
    let (ws, wv, wa, ww) = (warrior.strength.init, warrior.vitality.init, warrior.agility.init, warrior.will.init);

    let tank = definitions.professions.get("Tank").unwrap();
    let (ts, tv, ta, tw) = (tank.strength.init, tank.vitality.init, tank.agility.init, tank.will.init);

    // health = vitality at realm 0 (multiplier 1)
    let mut attacker = make_hero(ws, wv, wa, ww, &definitions);
    let mut defender = make_hero(ts, tv, ta, tw, &definitions);

    let (initial_mana, initial_stamina) = (attacker.mana, attacker.stamina);
    let (defender_initial_mana, defender_initial_stamina) = (defender.mana, defender.stamina);

    println!("before: warrior(str:{ws} agi:{wa} mana:{initial_mana} stamina:{initial_stamina}) vs tank(str:{ts} agi:{ta} mana:{defender_initial_mana} stamina:{defender_initial_stamina} defender_hp:{}", defender.health);

    // card 1 is punch_1 (strength-based attack)
    let report = attack(&definitions, 1, 0, 0, &mut attacker, &mut defender);
    let result = report.result;
    println!("{}", report.print_report(&definitions));

    println!("result:{result} -> after: warrior(str:{ws} agi:{wa} mana:{}/{initial_mana} stamina:{}/{initial_stamina}) vs tank(str:{ts} agi:{ta} mana:{}/{defender_initial_mana} stamina:{}/{defender_initial_stamina} hp:{})", attacker.mana, attacker.stamina, defender.mana, defender.stamina, defender.health);
}
