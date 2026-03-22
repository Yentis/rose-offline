use bevy::{ecs::prelude::Component, reflect::Reflect};
use rand::Rng;
use rose_data::StatusEffectType;

use crate::{
    components::{MoveMode, StatusEffects},
    data::PassiveRecoveryState,
};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Reflect)]
pub enum DamageCategory {
    Character,
    Npc,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Reflect)]
pub enum DamageType {
    Physical,
    Magic,
}

#[derive(Clone, Debug, Reflect)]
pub struct AbilityValuesAdjust {
    pub additional_damage_multiplier: f32,
    pub attack_speed: i32,
    pub attack_power: i32,
    pub avoid: i32,
    pub critical: i32,
    pub defence: i32,
    pub hit: i32,
    pub resistance: i32,
    pub max_health: i32,
    pub max_mana: i32,
    pub run_speed: f32,
}

impl From<&StatusEffects> for AbilityValuesAdjust {
    fn from(status_effects: &StatusEffects) -> Self {
        Self {
            additional_damage_multiplier: status_effects
                .get_status_effect_value(StatusEffectType::AdditionalDamageRate)
                .unwrap_or(100) as f32
                / 100.0,
            attack_speed: status_effects
                .get_status_effect_value(StatusEffectType::IncreaseAttackSpeed)
                .unwrap_or(0)
                - status_effects
                    .get_status_effect_value(StatusEffectType::DecreaseAttackSpeed)
                    .unwrap_or(0),
            attack_power: status_effects
                .get_status_effect_value(StatusEffectType::IncreaseAttackPower)
                .unwrap_or(0)
                - status_effects
                    .get_status_effect_value(StatusEffectType::DecreaseAttackPower)
                    .unwrap_or(0),
            avoid: status_effects
                .get_status_effect_value(StatusEffectType::IncreaseAvoid)
                .unwrap_or(0)
                - status_effects
                    .get_status_effect_value(StatusEffectType::DecreaseAvoid)
                    .unwrap_or(0),
            critical: status_effects
                .get_status_effect_value(StatusEffectType::IncreaseCritical)
                .unwrap_or(0)
                - status_effects
                    .get_status_effect_value(StatusEffectType::DecreaseCritical)
                    .unwrap_or(0),
            defence: status_effects
                .get_status_effect_value(StatusEffectType::IncreaseDefence)
                .unwrap_or(0)
                - status_effects
                    .get_status_effect_value(StatusEffectType::DecreaseDefence)
                    .unwrap_or(0),
            hit: status_effects
                .get_status_effect_value(StatusEffectType::IncreaseHit)
                .unwrap_or(0)
                - status_effects
                    .get_status_effect_value(StatusEffectType::DecreaseHit)
                    .unwrap_or(0),
            resistance: status_effects
                .get_status_effect_value(StatusEffectType::IncreaseResistance)
                .unwrap_or(0)
                - status_effects
                    .get_status_effect_value(StatusEffectType::DecreaseResistance)
                    .unwrap_or(0),
            max_health: status_effects
                .get_status_effect_value(StatusEffectType::IncreaseMaxHp)
                .unwrap_or(0),
            max_mana: status_effects
                .get_status_effect_value(StatusEffectType::IncreaseMaxMp)
                .unwrap_or(0),
            run_speed: (status_effects
                .get_status_effect_value(StatusEffectType::IncreaseMoveSpeed)
                .unwrap_or(0)
                - status_effects
                    .get_status_effect_value(StatusEffectType::DecreaseMoveSpeed)
                    .unwrap_or(0)) as f32,
        }
    }
}

#[derive(Component, Clone, Debug, Reflect)]
pub struct AbilityValues {
    pub is_driving: bool,
    pub damage_category: DamageCategory,
    pub level: i32,
    pub walk_speed: f32,
    pub run_speed: f32,
    pub vehicle_move_speed: f32,
    pub strength: i32,
    pub dexterity: i32,
    pub intelligence: i32,
    pub concentration: i32,
    pub charm: i32,
    pub sense: i32,
    pub max_health: i32,
    pub max_mana: i32,
    pub additional_health_recovery: i32,
    pub additional_mana_recovery: i32,
    pub attack_damage_type: DamageType,
    pub attack_power: i32,
    pub attack_speed: i32,
    pub passive_attack_speed: i32,
    pub attack_range: i32,
    pub hit: i32,
    pub defence: i32,
    pub resistance: i32,
    pub critical: i32,
    pub avoid: i32,
    pub vehicle_attack_power: i32,
    pub vehicle_attack_range: i32,
    pub vehicle_attack_speed: i32,
    pub vehicle_hit: i32,
    pub vehicle_defence: i32,
    pub vehicle_critical: i32,
    pub vehicle_avoid: i32,
    pub max_damage_sources: usize,
    pub drop_rate: i32,
    pub max_weight: i32,
    pub summon_owner_level: Option<i32>,
    pub summon_skill_level: Option<i32>,
    pub adjust: AbilityValuesAdjust,
    pub npc_store_buy_rate: i32,
    pub npc_store_sell_rate: i32,
    pub save_mana: i32,
}

#[allow(dead_code)]
impl AbilityValues {
    pub fn get_damage_category(&self) -> DamageCategory {
        self.damage_category
    }

    pub fn get_level(&self) -> i32 {
        self.level
    }

    pub fn get_walk_speed(&self) -> f32 {
        self.walk_speed
    }

    pub fn get_strength(&self) -> i32 {
        self.strength
    }

    pub fn get_dexterity(&self) -> i32 {
        self.dexterity
    }

    pub fn get_intelligence(&self) -> i32 {
        self.intelligence
    }

    pub fn get_concentration(&self) -> i32 {
        self.concentration
    }

    pub fn get_charm(&self) -> i32 {
        self.charm
    }

    pub fn get_sense(&self) -> i32 {
        self.sense
    }

    pub fn get_health_recovery(&self, recovery_state: PassiveRecoveryState) -> i32 {
        match recovery_state {
            PassiveRecoveryState::Normal => {
                ((self.get_additional_health_recovery() as f32
                    + (self.get_concentration() as f32 + 40.0) / 6.0)
                    / 6.0) as i32
            }
            PassiveRecoveryState::Sitting => {
                (self.get_additional_health_recovery() as f32
                    + ((((self.get_concentration() as f32 + 30.0) / 8.0) * 23.0) / 10.0))
                    as i32
            }
        }
    }

    pub fn get_additional_health_recovery(&self) -> i32 {
        self.additional_health_recovery
    }

    pub fn get_mana_recovery(&self, recovery_state: PassiveRecoveryState) -> i32 {
        match recovery_state {
            PassiveRecoveryState::Normal => 0,
            PassiveRecoveryState::Sitting => {
                (self.get_additional_mana_recovery() as f32
                    + ((((self.get_concentration() as f32 + 20.0) / 10.0) * 20.0) / 7.0))
                    as i32
            }
        }
    }

    pub fn get_additional_mana_recovery(&self) -> i32 {
        self.additional_mana_recovery
    }

    pub fn get_attack_damage_type(&self) -> DamageType {
        self.attack_damage_type
    }

    pub fn get_passive_attack_speed(&self) -> i32 {
        self.passive_attack_speed
    }

    pub fn get_attack_range(&self) -> i32 {
        if self.is_driving {
            self.vehicle_attack_range
        } else {
            self.attack_range
        }
    }

    pub fn get_max_damage_sources(&self) -> usize {
        self.max_damage_sources
    }

    pub fn get_drop_rate(&self) -> i32 {
        self.drop_rate
    }

    pub fn get_drop_gem(&self, npc_level: i32, npc_drop_item_rate: i32, rng: Option<i32>) -> u16 {
        let item_op_rng = if let Some(rng) = rng {
            rng
        } else {
            let mut rng = rand::thread_rng();
            rng.gen_range(1..=100)
        };

        let item_op = (((npc_level as f32 * 0.4) as i32 + (npc_drop_item_rate - 35) * 4 + 80
            - item_op_rng
            + self.get_charm())
            * 24
            / (item_op_rng + 13))
            - 100;

        if item_op > 0 {
            return if npc_level < 230 {
                (item_op % (npc_level + 70)) as u16
            } else {
                (item_op % 301) as u16
            };
        }

        0
    }

    pub fn get_drop_grade(&self, npc_level: i32, npc_drop_item_rate: i32, rng: Option<i32>) -> f32 {
        let item_grade_rng = if let Some(rng) = rng {
            rng
        } else {
            let mut rng = rand::thread_rng();
            rng.gen_range(1..=100)
        };

        ((((npc_drop_item_rate - 5) * 3 + 150 - (npc_level as f32 * 1.5) as i32 - item_grade_rng
            + self.get_charm()) as f32
            * 0.4)
            / (item_grade_rng + 30) as f32)
            - 1.0
    }

    pub fn max_weight(&self) -> i32 {
        self.max_weight
    }

    pub fn get_npc_store_buy_rate(&self) -> i32 {
        self.npc_store_buy_rate
    }

    pub fn get_npc_store_sell_rate(&self) -> i32 {
        self.npc_store_sell_rate
    }

    pub fn get_additional_damage_multipler(&self) -> f32 {
        self.adjust.additional_damage_multiplier
    }

    pub fn get_attack_speed(&self) -> i32 {
        if self.is_driving {
            self.vehicle_attack_speed + self.adjust.attack_speed
        } else {
            self.attack_speed + self.adjust.attack_speed
        }
    }

    pub fn get_attack_power(&self) -> i32 {
        if self.is_driving {
            self.vehicle_attack_power + self.adjust.attack_power
        } else {
            self.attack_power + self.adjust.attack_power
        }
    }

    pub fn get_avoid(&self) -> i32 {
        if self.is_driving {
            self.vehicle_avoid + self.adjust.avoid
        } else {
            self.avoid + self.adjust.avoid
        }
    }

    pub fn get_critical(&self) -> i32 {
        if self.is_driving {
            self.vehicle_critical + self.adjust.critical
        } else {
            self.critical + self.adjust.critical
        }
    }

    pub fn get_defence(&self) -> i32 {
        if self.is_driving {
            self.vehicle_defence + self.adjust.defence
        } else {
            self.defence + self.adjust.defence
        }
    }

    pub fn get_hit(&self) -> i32 {
        if self.is_driving {
            self.vehicle_hit + self.adjust.hit
        } else {
            self.hit + self.adjust.hit
        }
    }

    pub fn get_resistance(&self) -> i32 {
        self.resistance + self.adjust.resistance
    }

    pub fn get_max_health(&self) -> i32 {
        self.max_health + self.adjust.max_health
    }

    pub fn get_max_mana(&self) -> i32 {
        self.max_mana + self.adjust.max_mana
    }

    pub fn get_run_speed(&self) -> f32 {
        self.run_speed + self.adjust.run_speed
    }

    pub fn get_vehicle_move_speed(&self) -> f32 {
        self.vehicle_move_speed + self.adjust.run_speed
    }

    pub fn get_save_mana(&self) -> i32 {
        self.save_mana
    }

    pub fn get_move_speed(&self, move_mode: &MoveMode) -> f32 {
        match move_mode {
            MoveMode::Walk => self.get_walk_speed(),
            MoveMode::Run => self.get_run_speed(),
            MoveMode::Drive => self.get_vehicle_move_speed(),
        }
    }
}
