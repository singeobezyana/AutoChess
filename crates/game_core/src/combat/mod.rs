mod actions;
mod fsm;
mod spells;
mod types;

pub use types::{
    endless_wave_placements, format_hex_offset, wave_to_placements, AttackKind, BattleResult,
    CombatEvent, CombatUnit, LavaTile, Team, UnitPlacement, UnitRenderSnapshot, UnitState,
    UnitStatus, MAX_BATTLE_TICKS,
};

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use crate::aura::{ActiveAuras, AuraEmitters};
use crate::blessings::BlessingId;
use crate::board::HexBoard;
use crate::config::{GameConfig, HeroTrait};
use crate::elements::Element;
use crate::fixed_math::{fx_int, fx_pct, fx_ratio, Fixed};
use crate::formation::FormationAnalysis;
use crate::items::resolve_primary_orb;
use crate::stats::compute_derived_stats;
use crate::synergy::{DerivedSynergy, TeamSynergies};

/// Deterministic 20Hz `bevy_ecs`-powered battle simulation.
pub struct BattleSimulation {
    pub world: World,
    pub config: GameConfig,
    pub rng: ChaCha8Rng,
    pub board: HexBoard,
    pub tick: u32,
    pub player_synergies: TeamSynergies,
    pub enemy_synergies: TeamSynergies,
    pub player_formation: FormationAnalysis,
    pub enemy_formation: FormationAnalysis,
    pub player_blessings: Vec<BlessingId>,
    pub lava_tiles: Vec<LavaTile>,
    pub events: Vec<CombatEvent>,
    pub finished: Option<BattleResult>,
    pub(crate) entity_by_id: BTreeMap<u32, Entity>,
}

impl BattleSimulation {
    pub fn new(config: GameConfig, placements: &[UnitPlacement], seed: u64) -> Self {
        Self::new_with_blessings(config, placements, seed, &[])
    }

    pub fn new_with_blessings(
        config: GameConfig,
        placements: &[UnitPlacement],
        seed: u64,
        player_blessings: &[BlessingId],
    ) -> Self {
        let mut world = World::new();
        let mut board = HexBoard::default();
        let mut entity_by_id = BTreeMap::new();

        // Separate by team for synergy & formation analysis
        let mut player_syn_inputs = Vec::new();
        let mut enemy_syn_inputs = Vec::new();
        let mut player_form_inputs = Vec::new();
        let mut enemy_form_inputs = Vec::new();

        for (idx, p) in placements.iter().enumerate() {
            let runtime_id = (idx as u32) + 1;
            if let Some(def) = config.unit(&p.unit_def_id) {
                match p.team {
                    Team::Player => {
                        player_syn_inputs.push((def.id.as_str(), def.element));
                        player_form_inputs.push((runtime_id, p.hex, def.element));
                    }
                    Team::Enemy => {
                        enemy_syn_inputs.push((def.id.as_str(), def.element));
                        enemy_form_inputs.push((runtime_id, p.hex, def.element));
                    }
                }
            }
        }

        let player_synergies = TeamSynergies::compute(player_syn_inputs);
        let enemy_synergies = TeamSynergies::compute(enemy_syn_inputs);
        let player_formation = FormationAnalysis::analyze(&player_form_inputs);
        let enemy_formation = FormationAnalysis::analyze(&enemy_form_inputs);

        // Spawn ECS entities deterministically in placement order
        for (idx, p) in placements.iter().enumerate() {
            let runtime_id = (idx as u32) + 1;
            let Some(def) = config.unit(&p.unit_def_id) else {
                continue;
            };

            let (synergies, formation) = match p.team {
                Team::Player => (&player_synergies, &player_formation),
                Team::Enemy => (&enemy_synergies, &enemy_formation),
            };

            let in_cycle = formation.wuxing_cycle_units.contains(&runtime_id);
            let mut attrs = def.attributes().scaled_for_star(p.star);
            if in_cycle {
                // 五行轮转: +15% all attributes!
                attrs = attrs.boosted_pct(15);
            }

            let derived = compute_derived_stats(
                attrs,
                def.primary_attr,
                def.base_hp,
                def.base_atk,
                def.base_armor,
                p.star,
            );

            let item_specs: Vec<_> = p.items.iter().filter_map(|id| config.item(*id)).collect();

            let mut max_hp = derived.max_hp;
            let mut base_atk = derived.base_atk;
            let mut base_armor = derived.armor;
            let mut attack_speed_pct = derived.attack_speed_pct;
            let mut spell_power_pct = derived.spell_power_pct;
            let mut crit_chance_pct = 10;
            let mut lifesteal_pct = 0;
            let mut grants_chaos = in_cycle;

            let mut emitters: Vec<_> = def.innate_aura.iter().cloned().collect();

            for spec in &item_specs {
                max_hp += spec.bonus_hp;
                base_atk += fx_int(spec.bonus_atk);
                base_armor += fx_int(spec.bonus_armor);
                attack_speed_pct += fx_int(spec.bonus_as_pct);
                spell_power_pct += fx_int(spec.bonus_spell_pct);
                crit_chance_pct += spec.bonus_crit_pct;
                lifesteal_pct += spec.bonus_lifesteal_pct;
                if spec.grants_chaos_attack {
                    grants_chaos = true;
                }
                emitters.extend(spec.aura.iter().cloned());
            }

            // Pure element synergy bonuses
            match def.element {
                Element::Metal => {
                    let t = i32::from(synergies.pure_tier(Element::Metal));
                    if t > 0 {
                        crit_chance_pct += t * 12;
                        base_atk += fx_int(t * 10);
                    }
                }
                Element::Wood => {
                    let t = i32::from(synergies.pure_tier(Element::Wood));
                    if t > 0 {
                        max_hp += t * 180;
                        lifesteal_pct += t * 8;
                    }
                }
                Element::Water => {
                    let t = i32::from(synergies.pure_tier(Element::Water));
                    if t > 0 {
                        spell_power_pct += fx_int(t * 20);
                    }
                }
                Element::Fire => {
                    let t = i32::from(synergies.pure_tier(Element::Fire));
                    if t > 0 {
                        attack_speed_pct += fx_int(t * 18);
                    }
                }
                Element::Earth => {
                    let t = i32::from(synergies.pure_tier(Element::Earth));
                    if t > 0 {
                        base_armor += fx_int(t * 4);
                    }
                }
                Element::Chaos => {}
            }

            // 玄铁 (Earth + Metal): battle-start shield + CC immunity while shielded
            let xuan_tie_tier = synergies.derived_tier(DerivedSynergy::XuanTie);
            let mut shield = if xuan_tie_tier > 0 {
                (max_hp * if xuan_tie_tier >= 2 { 35 } else { 20 }) / 100
            } else {
                0
            };

            let has_blessing = |b: BlessingId| p.team == Team::Player && player_blessings.contains(&b);

            // Incoming generation links grant +5% dmg amp (+10% with WuxingResonance blessing!)
            let incoming_links = formation.incoming_link_count(runtime_id) as i32;
            let amp_per_link = if has_blessing(BlessingId::WuxingResonance) { 10 } else { 5 };
            let mut dmg_amp = fx_pct(incoming_links * amp_per_link);
            let mut start_mana = Fixed::ZERO;
            let mut hp_regen_per_sec = derived.hp_regen_per_sec;

            // Apply Roguelike Blessings for Player team
            if has_blessing(BlessingId::ManaSurge) {
                start_mana += fx_int(25);
            }
            if has_blessing(BlessingId::BloodFury) {
                attack_speed_pct += fx_int(25);
                lifesteal_pct += 15;
            }
            if has_blessing(BlessingId::BastionVow) {
                shield += (max_hp * 18) / 100;
            }
            if has_blessing(BlessingId::ArcaneOverload) {
                spell_power_pct += fx_int(35);
            }
            if has_blessing(BlessingId::LethalEdge) {
                crit_chance_pct += 25;
                base_atk += fx_int(20);
            }

            // Apply Hero-Specific Battle-Start Signature Traits
            match def.hero_trait {
                HeroTrait::FortressWall => shield += (max_hp * 25) / 100,
                HeroTrait::WindwalkCrit => crit_chance_pct += 15,
                HeroTrait::LivingBark => {
                    hp_regen_per_sec += fx_int(max_hp) * fx_ratio(25, 1000);
                }
                HeroTrait::TidalFury => start_mana += fx_int(30),
                HeroTrait::ChaosAscension => {
                    start_mana += fx_int(35);
                    dmg_amp += fx_pct(20);
                }
                _ => {}
            }
            start_mana = start_mana.min(fx_int(def.max_mana));

            let primary_orb = resolve_primary_orb(&item_specs, def.innate_orb);
            let attack_element = if grants_chaos {
                Element::Chaos
            } else {
                def.element
            };

            let unit = CombatUnit {
                runtime_id,
                unit_def_id: def.id.clone(),
                name: def.name.clone(),
                team: p.team,
                star: p.star,
                element: def.element,
                attack_element,
                primary_attr: def.primary_attr,
                attrs,
                hex: p.hex,
                state: UnitState::Idle,
                hp: max_hp,
                max_hp,
                hp_regen_accum: Fixed::ZERO,
                hp_regen_per_sec,
                shield,
                mana: start_mana,
                max_mana: def.max_mana,
                mana_per_attack: derived.mana_per_attack,
                base_atk,
                base_armor,
                attack_range: def.attack_range,
                base_attack_interval_ticks: def.attack_interval_ticks,
                attack_speed_pct,
                spell_power_pct,
                crit_chance_pct,
                lifesteal_pct,
                dmg_amp,
                primary_orb,
                hero_trait: def.hero_trait,
                trait_triggered: false,
                trait_stacks: 0,
                items: p.items.clone(),
                in_wuxing_cycle: in_cycle,
                xuan_tie_cc_immune: xuan_tie_tier > 0,
            };

            let entity = world
                .spawn((
                    unit,
                    UnitStatus::default(),
                    AuraEmitters { emitters },
                    ActiveAuras::default(),
                ))
                .id();
            entity_by_id.insert(runtime_id, entity);
            board.place(p.hex, runtime_id);
        }

        let mut sim = Self {
            world,
            config,
            rng: ChaCha8Rng::seed_from_u64(seed),
            board,
            tick: 0,
            player_synergies,
            enemy_synergies,
            player_formation,
            enemy_formation,
            player_blessings: player_blessings.to_vec(),
            lava_tiles: Vec::new(),
            events: Vec::new(),
            finished: None,
            entity_by_id,
        };

        // Initial aura scan at tick 0
        sim.scan_auras();
        sim
    }

    /// Run a single deterministic 50ms tick. Returns newly emitted events for this tick.
    pub fn step_tick(&mut self) -> Vec<CombatEvent> {
        if self.finished.is_some() {
            return Vec::new();
        }
        let start_ev_idx = self.events.len();
        self.tick += 1;

        // 1. Aura scan every 5 ticks (0.25s)
        if self.tick.is_multiple_of(5) {
            self.scan_auras();
        }

        // 2. Passive HP/Mana regen, DoTs (Burn, Poison, Lava), Status timers
        self.tick_statuses_and_hazards();

        // 3. Unit FSM step in deterministic runtime_id order
        let unit_ids: Vec<u32> = self.entity_by_id.keys().copied().collect();
        for uid in unit_ids {
            self.step_unit_fsm(uid);
        }

        // 4. Check victory/defeat/timeout
        self.check_battle_end();

        self.events[start_ev_idx..].to_vec()
    }

    /// Run simulation to completion (for headless server or fast-forward tests).
    pub fn run_to_completion(&mut self) -> BattleResult {
        while self.finished.is_none() {
            self.step_tick();
        }
        self.finished.unwrap_or(BattleResult {
            winner: None,
            ticks_elapsed: self.tick,
            surviving_player_units: 0,
            surviving_enemy_units: 0,
            player_damage_taken: 0,
            enemy_damage_taken: 0,
        })
    }

    /// Capture a render-ready snapshot of all units.
    pub fn snapshot_units(&self) -> Vec<UnitRenderSnapshot> {
        let mut out = Vec::with_capacity(self.entity_by_id.len());
        for &entity in self.entity_by_id.values() {
            let (Some(u), Some(st), Some(auras), Some(emitters)) = (
                self.world.get::<CombatUnit>(entity),
                self.world.get::<UnitStatus>(entity),
                self.world.get::<ActiveAuras>(entity),
                self.world.get::<AuraEmitters>(entity),
            ) else {
                continue;
            };

            let (visual_from_hex, move_progress_pct) = match u.state {
                UnitState::Moving {
                    from_hex,
                    ticks_remaining,
                    total_ticks,
                    ..
                } if total_ticks > 0 => {
                    let done = total_ticks.saturating_sub(ticks_remaining);
                    (from_hex, ((done * 100) / total_ticks).min(100) as u8)
                }
                _ => (u.hex, 100),
            };

            let eff_armor = u.effective_armor(auras, st);
            let effective_armor_x10 = (eff_armor * fx_int(10)).round().to_num::<i32>();

            out.push(UnitRenderSnapshot {
                runtime_id: u.runtime_id,
                unit_def_id: u.unit_def_id.clone(),
                name: u.name.clone(),
                team: u.team,
                star: u.star,
                element: u.element,
                attack_element: u.attack_element,
                primary_attr: u.primary_attr,
                hex: u.hex,
                visual_from_hex,
                move_progress_pct,
                hp: u.hp.max(0),
                max_hp: u.max_hp,
                shield: u.shield,
                mana: u.mana.floor().to_num::<i32>().clamp(0, u.max_mana),
                max_mana: u.max_mana,
                alive: u.is_alive(),
                stunned: matches!(u.state, UnitState::Stunned { .. }),
                slowed: st.slow_ticks > 0,
                poisoned_stacks: st.poison_stacks,
                in_wuxing_cycle: u.in_wuxing_cycle,
                primary_orb: u.primary_orb,
                has_aura: !emitters.emitters.is_empty(),
                effective_armor_x10,
            });
        }
        out
    }

    fn scan_auras(&mut self) {
        let mut sources = Vec::new();
        for &entity in self.entity_by_id.values() {
            let Some(u) = self.world.get::<CombatUnit>(entity) else {
                continue;
            };
            if !u.is_alive() {
                continue;
            }
            if let Some(emitters) = self.world.get::<AuraEmitters>(entity) {
                if !emitters.emitters.is_empty() {
                    sources.push((u.team, u.hex, emitters.emitters.clone()));
                }
            }
        }

        for &entity in self.entity_by_id.values() {
            let Some((alive, team, hex)) = self
                .world
                .get::<CombatUnit>(entity)
                .map(|u| (u.is_alive(), u.team, u.hex))
            else {
                continue;
            };
            let Some(mut active) = self.world.get_mut::<ActiveAuras>(entity) else {
                continue;
            };
            active.clear();
            if !alive {
                continue;
            }
            for (src_team, src_hex, specs) in &sources {
                let dist = hex.unsigned_distance_to(*src_hex);
                for spec in specs {
                    let team_matches = if spec.target_allies {
                        *src_team == team
                    } else {
                        *src_team != team
                    };
                    if team_matches && dist <= spec.radius_hex {
                        active.apply_candidate(spec);
                    }
                }
            }
            active.finalize();
        }
    }

    fn tick_statuses_and_hazards(&mut self) {
        for tile in &mut self.lava_tiles {
            tile.ticks_remaining = tile.ticks_remaining.saturating_sub(1);
        }
        self.lava_tiles.retain(|t| t.ticks_remaining > 0);

        let is_one_sec = self.tick.is_multiple_of(20);
        let ids: Vec<u32> = self.entity_by_id.keys().copied().collect();

        for uid in ids {
            let Some(&entity) = self.entity_by_id.get(&uid) else {
                continue;
            };
            let Some((alive, team, hex, max_hp, aura_mana_regen)) = (|| {
                let u = self.world.get::<CombatUnit>(entity)?;
                let auras = self.world.get::<ActiveAuras>(entity)?;
                Some((u.is_alive(), u.team, u.hex, u.max_hp, auras.total_mana_regen_bonus))
            })() else {
                continue;
            };
            if !alive {
                continue;
            }

            let mut dot_damage = 0;
            if let Some(mut st) = self.world.get_mut::<UnitStatus>(entity) {
                if st.armor_shred_ticks > 0 {
                    st.armor_shred_ticks -= 1;
                    if st.armor_shred_ticks == 0 {
                        st.armor_shred_amount = 0;
                    }
                }
                if st.slow_ticks > 0 {
                    st.slow_ticks -= 1;
                }
                if st.burn_ticks > 0 {
                    st.burn_ticks -= 1;
                    if is_one_sec {
                        dot_damage += st.burn_dps;
                    }
                }
                if is_one_sec && st.poison_stacks > 0 {
                    dot_damage += (st.poison_stacks as i32) * 12;
                }
            }

            if is_one_sec {
                for tile in &self.lava_tiles {
                    if tile.owner_team != team && tile.hex == hex {
                        dot_damage += ((max_hp * tile.pct_hp_per_sec) / 100).max(15);
                    }
                }
            }

            if let Some(mut u) = self.world.get_mut::<CombatUnit>(entity) {
                let regen_step = u.hp_regen_per_sec * fx_ratio(1, 20);
                u.hp_regen_accum += regen_step;
                if u.hp_regen_accum >= Fixed::ONE {
                    let heal = u.hp_regen_accum.floor().to_num::<i32>();
                    u.hp_regen_accum -= fx_int(heal);
                    u.hp = (u.hp + heal).min(u.max_hp);
                }
                if aura_mana_regen > Fixed::ZERO {
                    let max_m = fx_int(u.max_mana);
                    u.mana = (u.mana + aura_mana_regen * fx_ratio(1, 20)).min(max_m);
                }
            }

            if dot_damage > 0 {
                self.apply_raw_damage(0, uid, dot_damage, Element::Fire);
            }
        }
    }
}
