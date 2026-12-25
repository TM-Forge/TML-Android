//! Breathing: `LivingEntity.baseTick`'s air supply, the part that raises or
//! lowers it. A player (`motion/environment.rs`) and a mob (`mobs/ai.rs`)
//! work out what vanilla does this tick, `breathe` gives it back clamped to
//! what the air supply accepts, and the caller applies the answer. Servers
//! only: the callers keep it off a client's prediction.

/// One tick of breathing: whether the entity can breathe, how much air it
/// loses when it cannot and how much it gains when it can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Breath {
    pub can_breathe: bool,
    /// `decreaseAirSupply`: 1, or 0 by the oxygen bonus's chance, for an
    /// entity that drowns; 1 for one that would not.
    pub consume: i32,
    /// `increaseAirSupply`: 4 for one that can breathe, 0 for one that drowns
    /// or is held under by the nautilus' breath.
    pub refill: i32,
}

/// `vanilla`'s breathing, clamped to what the air supply accepts.
pub fn breathe(vanilla: Breath) -> Breath {
    Breath {
        can_breathe: vanilla.can_breathe,
        consume: vanilla.consume.max(0),
        refill: vanilla.refill.max(0),
    }
}

/// A drowning tick as the mods left it.
pub struct Drowning {
    pub damage: Option<f32>,
}

/// `breath` applied to `air` (`apply`), then `LivingEntity.baseTick`'s
/// drowning. An entity that drowns is set to 0 air.
pub fn drown(air: &mut i32, breath: Breath) -> Option<Drowning> {
    let (next, drowned) = apply(*air, 300, breath);
    *air = if drowned { *air - breath.consume } else { next };
    if !drowned {
        return None;
    }
    *air = 0;
    Some(Drowning { damage: Some(2.0) })
}

/// The air supply after `breath`: raised up to `max` when it can breathe,
/// lowered otherwise. The second is whether the entity now drowns
/// (`LivingEntity.shouldTakeDrowningDamage`: -20 or less), and its air is
/// then 0.
pub fn apply(air: i32, max: i32, breath: Breath) -> (i32, bool) {
    if breath.can_breathe {
        return (air.max((air + breath.refill).min(max)), false);
    }
    let air = air - breath.consume;
    if air <= -20 { (0, true) } else { (air, false) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VANILLA: Breath = Breath {
        can_breathe: true,
        consume: 1,
        refill: 4,
    };

    #[test]
    fn air_refills_up_to_the_maximum() {
        assert_eq!(apply(100, 300, VANILLA), (104, false));
        assert_eq!(apply(299, 300, VANILLA), (300, false));
        assert_eq!(apply(300, 300, VANILLA), (300, false));
        // A refill of 0 leaves it, as does one that would pass the maximum.
        let held = Breath {
            refill: 0,
            ..VANILLA
        };
        assert_eq!(apply(120, 300, held), (120, false));
    }

    #[test]
    fn air_runs_down_and_drowns_at_minus_twenty() {
        let drowning = Breath {
            can_breathe: false,
            consume: 1,
            refill: 0,
        };
        assert_eq!(apply(300, 300, drowning), (299, false));
        assert_eq!(apply(-18, 300, drowning), (-19, false));
        assert_eq!(apply(-19, 300, drowning), (0, true));
        // The oxygen bonus can spare a tick, and a mod can take more.
        let spared = Breath {
            consume: 0,
            ..drowning
        };
        assert_eq!(apply(-19, 300, spared), (-19, false));
        let gas = Breath {
            consume: 30,
            ..drowning
        };
        assert_eq!(apply(20, 300, gas), (-10, false));
        assert_eq!(apply(10, 300, gas), (0, true));
    }

    #[test]
    fn negative_amounts_are_clamped() {
        assert_eq!(breathe(VANILLA), VANILLA);
        let negative = Breath {
            can_breathe: false,
            consume: -3,
            refill: -2,
        };
        assert_eq!(breathe(negative).consume, 0);
        assert_eq!(breathe(negative).refill, 0);
    }
}
