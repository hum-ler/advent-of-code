use std::fmt::Display;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_1(input)?))
}

pub fn part_2(input: &str) -> Result<Box<dyn Display>> {
    Ok(Box::new(solution::part_2(input)?))
}

mod solution {
    use std::{cmp::min, str::FromStr};

    use anyhow::{Result, bail};

    pub(super) fn part_1(input: &str) -> Result<u32> {
        let boss = input.parse()?;
        let player = Player::default();

        let arena = Arena::new(player, boss);

        let mut min_mana = u32::MAX;
        min_mana_victory(GameMode::Normal, arena, 0, &mut min_mana);

        Ok(min_mana)
    }

    pub(super) fn part_2(input: &str) -> Result<u32> {
        let boss = input.parse()?;
        let player = Player::default();

        let arena = Arena::new(player, boss);

        let mut min_mana = u32::MAX;
        min_mana_victory(GameMode::Hard, arena, 0, &mut min_mana);

        Ok(min_mana)
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Player {
        hit_points: u32,
        mana: u32,
    }

    impl Default for Player {
        fn default() -> Self {
            Self {
                hit_points: 50,
                mana: 500,
            }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Boss {
        hit_points: u32,
        damage: u32,
    }

    impl FromStr for Boss {
        type Err = anyhow::Error;

        fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
            let mut boss = Boss {
                hit_points: 0,
                damage: 0,
            };

            for line in s.lines() {
                if line.starts_with("Hit Points: ") {
                    boss.hit_points = line.trim_start_matches("Hit Points: ").parse()?;
                } else if line.starts_with("Damage: ") {
                    boss.damage = line.trim_start_matches("Damage: ").parse()?;
                } else {
                    bail!("Invalid input: {}", line);
                }
            }

            Ok(boss)
        }
    }

    /// Index of Magic Missile into [Arena::timers], [MANA_COST] and [SPELL_DURATION].
    const MAGIC_MISSILE: usize = 0;

    /// Index of Drain into [Arena::timers], [MANA_COST] and [SPELL_DURATION].
    const DRAIN: usize = 1;

    /// Index of Shield into [Arena::timers], [MANA_COST] and [SPELL_DURATION].
    const SHIELD: usize = 2;

    /// Index of Poison into [Arena::timers], [MANA_COST] and [SPELL_DURATION].
    const POISON: usize = 3;

    /// Index of Recharge into [Arena::timers], [MANA_COST] and [SPELL_DURATION].
    const RECHARGE: usize = 4;

    /// Cost of casting a spell.
    const MANA_COST: [u32; 5] = [53, 73, 113, 173, 229];

    /// The number of turns that a spell will last.
    ///
    /// Note that spells with "immediate" effect take the value Some(1) because it will be resolved
    /// right after casting, at the very beginning of the boss's turn.
    const SPELL_DURATION: [Option<u8>; 5] = [Some(1), Some(1), Some(6), Some(6), Some(5)];

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Arena {
        player: Player,
        boss: Boss,
        timers: [Option<u8>; 5],
    }

    impl Arena {
        fn new(player: Player, boss: Boss) -> Self {
            Self {
                player,
                boss,
                timers: [None; 5],
            }
        }
    }

    /// Casts the chosen spell and resolves combat.
    ///
    /// Returns the modified [Arena] and the mana cost of the spell, or None if the chosen spell
    /// cannot be cast (either because the timer is still running, or the cost is too high).
    ///
    /// Note that the returned mana cost can be 0 if the player or the boss is defeated *before* the
    /// spell is actually cast.
    fn cast_and_resolve(game_mode: GameMode, spell: usize, arena: &Arena) -> Option<(Arena, u32)> {
        let mut arena = *arena;
        let mut cost = 0;

        // Player's turn.

        // Handle hard mode.
        if matches!(game_mode, GameMode::Hard) {
            arena.player.hit_points = arena.player.hit_points.saturating_sub(1);

            // Early return if player is defeated.
            if arena.player.hit_points == 0 {
                return Some((arena, cost));
            }
        }

        resolve_effects(&mut arena);

        // Early return if boss is defeated.
        if arena.boss.hit_points == 0 {
            return Some((arena, cost));
        }

        // Cast the spell.
        cost = MANA_COST[spell];
        if arena.timers[spell].is_none() && cost <= arena.player.mana {
            arena.timers[spell] = SPELL_DURATION[spell];
            arena.player.mana -= cost;
        } else {
            return None;
        }

        // Boss's turn.

        resolve_effects(&mut arena);

        // Again, early return if boss is defeated.
        if arena.boss.hit_points == 0 {
            return Some((arena, cost));
        }

        // Apply damage to player.
        let mut damage = arena.boss.damage;
        if arena.timers[SHIELD].is_some() {
            damage = damage.saturating_sub(7);
        };
        if damage == 0 {
            damage = 1;
        }
        arena.player.hit_points = arena.player.hit_points.saturating_sub(damage);

        Some((arena, cost))
    }

    /// Resolves the effects and updates the timers for all spells.
    fn resolve_effects(arena: &mut Arena) {
        if arena.timers[MAGIC_MISSILE].is_some() {
            magic_missile(arena);
        }
        if arena.timers[DRAIN].is_some() {
            drain(arena);
        }
        if arena.timers[POISON].is_some() {
            poison(arena);
        }
        if arena.timers[RECHARGE].is_some() {
            recharge(arena);
        }

        arena.timers.iter_mut().for_each(|timer| {
            *timer = timer.filter(|&turns| turns > 1).map(|turns| turns - 1);
        });
    }

    fn magic_missile(arena: &mut Arena) {
        arena.boss.hit_points = arena.boss.hit_points.saturating_sub(4);
    }

    fn drain(arena: &mut Arena) {
        arena.boss.hit_points = arena.boss.hit_points.saturating_sub(2);
        arena.player.hit_points += 2;
    }

    fn poison(arena: &mut Arena) {
        arena.boss.hit_points = arena.boss.hit_points.saturating_sub(3);
    }

    fn recharge(arena: &mut Arena) {
        arena.player.mana += 101;
    }

    /// Finds the min mana cost for a victory for the player over the boss.
    fn min_mana_victory(game_mode: GameMode, arena: Arena, mana: u32, min_mana: &mut u32) {
        if *min_mana <= mana {
            return;
        }

        if arena.player.hit_points == 0 {
            return;
        }

        if arena.boss.hit_points == 0 {
            *min_mana = min(*min_mana, mana);
            return;
        }

        [MAGIC_MISSILE, DRAIN, SHIELD, POISON, RECHARGE]
            .into_iter()
            .for_each(|spell| {
                if let Some((arena, cost)) = cast_and_resolve(game_mode, spell, &arena) {
                    min_mana_victory(game_mode, arena, mana + cost, min_mana);
                }
            })
    }

    #[derive(Clone, Copy)]
    enum GameMode {
        Normal,
        Hard,
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn example_1_a() {
            let mut arena = Arena {
                player: Player {
                    hit_points: 10,
                    mana: 250,
                },
                boss: Boss {
                    hit_points: 13,
                    damage: 8,
                },
                timers: [None; 5],
            };
            let mut cost;

            (arena, cost) = cast_and_resolve(GameMode::Normal, POISON, &arena).unwrap();
            assert_eq!(
                arena,
                Arena {
                    player: Player {
                        hit_points: 2,
                        mana: 77
                    },
                    boss: Boss {
                        hit_points: 10,
                        damage: 8
                    },
                    timers: [None, None, None, Some(5), None],
                }
            );
            assert_eq!(cost, MANA_COST[POISON]);

            (arena, cost) = cast_and_resolve(GameMode::Normal, MAGIC_MISSILE, &arena).unwrap();
            assert_eq!(
                arena,
                Arena {
                    player: Player {
                        hit_points: 2,
                        mana: 24,
                    },
                    boss: Boss {
                        hit_points: 0,
                        damage: 8
                    },
                    timers: [None, None, None, Some(3), None],
                }
            );
            assert_eq!(cost, MANA_COST[MAGIC_MISSILE]);
        }

        #[test]
        fn example_1_b() {
            let mut arena = Arena {
                player: Player {
                    hit_points: 10,
                    mana: 250,
                },
                boss: Boss {
                    hit_points: 14,
                    damage: 8,
                },
                timers: [None; 5],
            };
            let mut cost;

            (arena, cost) = cast_and_resolve(GameMode::Normal, RECHARGE, &arena).unwrap();
            assert_eq!(
                arena,
                Arena {
                    player: Player {
                        hit_points: 2,
                        mana: 122,
                    },
                    boss: Boss {
                        hit_points: 14,
                        damage: 8
                    },
                    timers: [None, None, None, None, Some(4)],
                }
            );
            assert_eq!(cost, MANA_COST[RECHARGE]);

            (arena, cost) = cast_and_resolve(GameMode::Normal, SHIELD, &arena).unwrap();
            assert_eq!(
                arena,
                Arena {
                    player: Player {
                        hit_points: 1,
                        mana: 211,
                    },
                    boss: Boss {
                        hit_points: 14,
                        damage: 8
                    },
                    timers: [None, None, Some(5), None, Some(2)],
                }
            );
            assert_eq!(cost, MANA_COST[SHIELD]);

            (arena, cost) = cast_and_resolve(GameMode::Normal, DRAIN, &arena).unwrap();
            assert_eq!(
                arena,
                Arena {
                    player: Player {
                        hit_points: 2,
                        mana: 340,
                    },
                    boss: Boss {
                        hit_points: 12,
                        damage: 8
                    },
                    timers: [None, None, Some(3), None, None],
                }
            );
            assert_eq!(cost, MANA_COST[DRAIN]);

            (arena, cost) = cast_and_resolve(GameMode::Normal, POISON, &arena).unwrap();
            assert_eq!(
                arena,
                Arena {
                    player: Player {
                        hit_points: 1,
                        mana: 167,
                    },
                    boss: Boss {
                        hit_points: 9,
                        damage: 8
                    },
                    timers: [None, None, Some(1), Some(5), None],
                }
            );
            assert_eq!(cost, MANA_COST[POISON]);

            (arena, cost) = cast_and_resolve(GameMode::Normal, MAGIC_MISSILE, &arena).unwrap();
            assert_eq!(
                arena,
                Arena {
                    player: Player {
                        hit_points: 1,
                        mana: 114,
                    },
                    boss: Boss {
                        hit_points: 0,
                        damage: 8
                    },
                    timers: [None, None, None, Some(3), None],
                }
            );
            assert_eq!(cost, MANA_COST[MAGIC_MISSILE]);
        }
    }
}
