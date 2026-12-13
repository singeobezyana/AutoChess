pub mod aura;
pub mod blessings;
pub mod board;
pub mod combat;
pub mod config;
pub mod damage;
pub mod economy;
pub mod elements;
pub mod fixed_math;
pub mod formation;
pub mod items;
pub mod protocol;
pub mod stats;
pub mod synergy;

#[cfg(test)]
mod tests {
    use crate::aura::{ActiveAuras, AuraKind, AuraSpec};
    use crate::board::offset_to_hex;
    use crate::combat::{BattleSimulation, Team, UnitPlacement};
    use crate::config::GameConfig;
    use crate::elements::{elemental_counter_effect, elemental_multiplier_pct, Element, ElementalCounterEffect};
    use crate::fixed_math::{fx_int, war3_armor_multiplier};
    use crate::formation::FormationAnalysis;
    use crate::items::{resolve_primary_orb, ItemId, OrbEffect};
    use crate::synergy::{DerivedSynergy, TeamSynergies};

    #[test]
    fn test_war3_armor_formula() {
        // 0 armor => 1.0x
        assert!((war3_armor_multiplier(fx_int(0)).to_num::<f64>() - 1.0).abs() < 1e-6);

        // +10 armor => 1 / (1 + 0.6) = 0.625x (60% EHP increase)
        let m10 = war3_armor_multiplier(fx_int(10)).to_num::<f64>();
        assert!((m10 - 0.625).abs() < 1e-6, "expected 0.625 got {m10}");

        // -5 armor => 2 - 0.94^5 = 2 - 0.7339040224 = 1.2660959776
        let mn5 = war3_armor_multiplier(fx_int(-5)).to_num::<f64>();
        let expected = 2.0 - 0.94_f64.powi(5);
        assert!((mn5 - expected).abs() < 1e-5, "expected {expected} got {mn5}");
    }

    #[test]
    fn test_five_elements_matrix_and_effects() {
        assert_eq!(elemental_multiplier_pct(Element::Metal, Element::Wood), 135);
        assert_eq!(elemental_multiplier_pct(Element::Metal, Element::Water), 85);
        assert_eq!(elemental_multiplier_pct(Element::Metal, Element::Fire), 80);
        assert_eq!(elemental_multiplier_pct(Element::Chaos, Element::Fire), 100);
        assert_eq!(elemental_multiplier_pct(Element::Fire, Element::Chaos), 100);

        assert_eq!(
            elemental_counter_effect(Element::Metal, Element::Wood),
            Some(ElementalCounterEffect::MetalArmorShred)
        );
        assert_eq!(
            elemental_counter_effect(Element::Wood, Element::Earth),
            Some(ElementalCounterEffect::WoodLifesteal)
        );
        assert_eq!(
            elemental_counter_effect(Element::Water, Element::Fire),
            Some(ElementalCounterEffect::WaterChillAndManaBurn)
        );
        assert_eq!(
            elemental_counter_effect(Element::Fire, Element::Metal),
            Some(ElementalCounterEffect::FireBurnDot)
        );
        assert_eq!(
            elemental_counter_effect(Element::Earth, Element::Water),
            Some(ElementalCounterEffect::EarthStun)
        );
    }

    #[test]
    fn test_aura_stacking_rules() {
        let mut active = ActiveAuras::default();
        // Same aura_id ("brilliance_aura"): highest wins (5 beats 2)
        active.apply_candidate(&AuraSpec {
            aura_id: "brilliance_aura".into(),
            kind: AuraKind::ManaRegenBonus,
            value: 2,
            radius_hex: 2,
            target_allies: true,
        });
        active.apply_candidate(&AuraSpec {
            aura_id: "brilliance_aura".into(),
            kind: AuraKind::ManaRegenBonus,
            value: 5,
            radius_hex: 2,
            target_allies: true,
        });
        // Different aura_id ("devotion_aura"): stacks independently
        active.apply_candidate(&AuraSpec {
            aura_id: "devotion_aura".into(),
            kind: AuraKind::ArmorBonus,
            value: 6,
            radius_hex: 2,
            target_allies: true,
        });
        active.finalize();

        assert_eq!(active.total_mana_regen_bonus, fx_int(5));
        assert_eq!(active.total_armor_bonus, fx_int(6));
    }

    #[test]
    fn test_all_15_item_combinations_and_orb_slot() {
        let config = GameConfig::load_embedded().expect("RON config should load");
        let mut results = std::collections::BTreeSet::new();
        for i in 0..5 {
            for j in i..5 {
                let a = ItemId::BASE_ORBS[i];
                let b = ItemId::BASE_ORBS[j];
                let ab = ItemId::combine(a, b).expect("pair must combine");
                let ba = ItemId::combine(b, a).expect("reverse pair must combine");
                assert_eq!(ab, ba, "combination must be order-independent");
                assert!(config.item(ab).is_some(), "item {ab:?} missing from items.ron");
                results.insert(format!("{ab:?}"));
            }
        }
        assert_eq!(results.len(), 15, "C(5,2)+5 must yield 15 distinct combined items");

        // Primary orb slot precedence: equipped orb overrides innate orb; first equipped orb wins
        let frost = config.item(ItemId::OrbOfFrost).unwrap();
        let flame = config.item(ItemId::OrbOfFlame).unwrap();
        assert_eq!(
            resolve_primary_orb(&[frost, flame], Some(OrbEffect::Corrosion)),
            Some(OrbEffect::Frost)
        );
        assert_eq!(
            resolve_primary_orb(&[], Some(OrbEffect::Corrosion)),
            Some(OrbEffect::Corrosion)
        );
    }

    #[test]
    fn test_derived_synergies_and_wuxing_formation_cycle() {
        let syn = TeamSynergies::compute([
            ("iron_guard", Element::Metal),
            ("tide_acolyte", Element::Water),
            ("spirit_archer", Element::Wood),
            ("ember_imp", Element::Fire),
            ("stone_monk", Element::Earth),
        ]);
        for d in DerivedSynergy::ALL {
            assert_eq!(syn.derived_tier(d), 1, "{d:?} should be active at tier 1");
        }

        // Place 5 adjacent units in generation chain: Metal -> Water -> Wood -> Fire -> Earth
        let chain = vec![
            (1, offset_to_hex(1, 3), Element::Metal),
            (2, offset_to_hex(2, 3), Element::Water),
            (3, offset_to_hex(3, 3), Element::Wood),
            (4, offset_to_hex(4, 3), Element::Fire),
            (5, offset_to_hex(5, 3), Element::Earth),
        ];
        let analysis = FormationAnalysis::analyze(&chain);
        assert_eq!(analysis.links.len(), 4);
        assert!(analysis.is_wuxing_cycle_active());
        assert_eq!(analysis.wuxing_cycle_units.len(), 5);
    }

    #[test]
    fn test_bit_exact_battle_determinism() {
        let config = GameConfig::load_embedded().expect("RON config should load");
        let placements = vec![
            UnitPlacement {
                unit_def_id: "gilded_paladin".into(),
                star: 2,
                team: Team::Player,
                hex: offset_to_hex(2, 3),
                items: vec![ItemId::OrbOfCorrosion],
            },
            UnitPlacement {
                unit_def_id: "frost_mage".into(),
                star: 2,
                team: Team::Player,
                hex: offset_to_hex(3, 3),
                items: vec![ItemId::PolarStaff],
            },
            UnitPlacement {
                unit_def_id: "phoenix_lord".into(),
                star: 1,
                team: Team::Player,
                hex: offset_to_hex(4, 4),
                items: vec![ItemId::OrbOfFlame],
            },
            UnitPlacement {
                unit_def_id: "mountain_king".into(),
                star: 2,
                team: Team::Enemy,
                hex: offset_to_hex(2, 1),
                items: vec![ItemId::TitanAegis],
            },
            UnitPlacement {
                unit_def_id: "abyss_naga".into(),
                star: 2,
                team: Team::Enemy,
                hex: offset_to_hex(3, 0),
                items: vec![ItemId::OrbOfFrost],
            },
            UnitPlacement {
                unit_def_id: "venom_druid".into(),
                star: 2,
                team: Team::Enemy,
                hex: offset_to_hex(4, 0),
                items: vec![ItemId::OrbOfSoul],
            },
        ];

        let mut sim_a = BattleSimulation::new(config.clone(), &placements, 0xDEAD_BEEF_1234);
        let res_a = sim_a.run_to_completion();

        let mut sim_b = BattleSimulation::new(config, &placements, 0xDEAD_BEEF_1234);
        let res_b = sim_b.run_to_completion();

        assert_eq!(res_a.winner, res_b.winner);
        assert_eq!(res_a.ticks_elapsed, res_b.ticks_elapsed);
        assert_eq!(sim_a.events.len(), sim_b.events.len());
        assert_eq!(
            ron::to_string(&sim_a.events).unwrap(),
            ron::to_string(&sim_b.events).unwrap(),
            "Event streams must be 100% bit-exact for the same seed"
        );
    }

    #[test]
    fn test_corrosion_orb_no_double_shred() {
        use crate::damage::{resolve_damage_pipeline, DamageInput};
        use rand::SeedableRng;
        use rand_chacha::ChaCha8Rng;

        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let first_hit = resolve_damage_pipeline(
            &DamageInput {
                base_damage: fx_int(100),
                flat_bonus: fx_int(0),
                dmg_amp: fx_int(0),
                crit_chance_pct: 0,
                crit_mult_pct: 175,
                dodge_chance_pct: 0,
                atk_element: Element::Earth,
                def_element: Element::Earth,
                target_armor: fx_int(5),
                target_has_corrosion_shred: false,
                primary_orb: Some(OrbEffect::Corrosion),
                is_basic_attack: true,
                attacker_lifesteal_pct: 0,
                target_shield: 0,
            },
            &mut rng,
        );
        // 5 armor - 5 corrosion = 0 effective armor
        assert_eq!(first_hit.effective_armor, fx_int(0));

        // On second hit, target's effective_armor already reflects the active -5 debuff (= 0).
        // Pipeline must NOT subtract another 5!
        let second_hit = resolve_damage_pipeline(
            &DamageInput {
                base_damage: fx_int(100),
                flat_bonus: fx_int(0),
                dmg_amp: fx_int(0),
                crit_chance_pct: 0,
                crit_mult_pct: 175,
                dodge_chance_pct: 0,
                atk_element: Element::Earth,
                def_element: Element::Earth,
                target_armor: fx_int(0),
                target_has_corrosion_shred: true,
                primary_orb: Some(OrbEffect::Corrosion),
                is_basic_attack: true,
                attacker_lifesteal_pct: 0,
                target_shield: 0,
            },
            &mut rng,
        );
        assert_eq!(second_hit.effective_armor, fx_int(0));
        assert_eq!(first_hit.final_damage, second_hit.final_damage);
    }

    #[test]
    fn test_battle_result_perspective_flip() {
        use crate::combat::BattleResult;

        let a_view = BattleResult {
            winner: Some(Team::Player),
            ticks_elapsed: 120,
            surviving_player_units: 3,
            surviving_enemy_units: 0,
            player_damage_taken: 0,
            enemy_damage_taken: 8,
        };
        let b_view = a_view.flipped_perspective();
        assert_eq!(b_view.winner, Some(Team::Enemy));
        assert_eq!(b_view.surviving_player_units, 0);
        assert_eq!(b_view.surviving_enemy_units, 3);
        assert_eq!(b_view.player_damage_taken, 8);
        assert_eq!(b_view.enemy_damage_taken, 0);
    }

    #[test]
    fn test_blessings_hero_traits_and_endless_waves() {
        use crate::blessings::BlessingId;
        use crate::combat::endless_wave_placements;
        use crate::economy::PlayerState;
        use rand::SeedableRng;
        use rand_chacha::ChaCha8Rng;

        let config = GameConfig::load_embedded().expect("RON config with hero traits must load");
        assert_eq!(config.unit_list.len(), 16);
        for u in &config.unit_list {
            assert!(!u.title.is_empty(), "hero {} missing title", u.id);
            assert!(!u.lore.is_empty(), "hero {} missing lore", u.id);
        }

        let mut rng = ChaCha8Rng::seed_from_u64(0x1234);
        let mut ps = PlayerState::new(1, "Tester");
        let base_cap = ps.max_board_units();
        ps.apply_blessing(BlessingId::TacticianCrown, &mut rng);
        assert_eq!(ps.max_board_units(), base_cap + 1);

        let rolled = BlessingId::roll_three(&ps.blessings, &mut rng);
        assert_eq!(rolled.len(), 3);
        assert!(!rolled.contains(&BlessingId::TacticianCrown));

        // Verify endless wave generation for Round 9+
        let endless = endless_wave_placements(10, &config, &mut rng);
        assert!(endless.len() >= 6);
    }
}
