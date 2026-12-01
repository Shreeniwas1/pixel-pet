//! The road to level 100: what each level brings. Hats live in `wardrobe`, things for the room in
//! `garden`; the titles and the trails behind the pet are here. A level that brings nothing new
//! brings a small surprise instead, and the round ones a party.

use crate::{garden, wardrobe};

/// The highest level.
pub(crate) const MAX: u32 = 100;

/// A name for how far along it is, from these levels on.
pub(crate) const TITLES: [(u32, &str); 11] = [
    (1, "HATCHLING"),
    (10, "BUDDY"),
    (20, "PAL"),
    (30, "SIDEKICK"),
    (40, "PARTNER"),
    (50, "HERO"),
    (60, "CHAMPION"),
    (70, "MASTER"),
    (80, "SAGE"),
    (90, "MYTHIC"),
    (100, "LEGEND"),
];

/// What can follow the pet as it walks about, and the level that brings each. `trail` numbers
/// them from 1 (0 is none).
pub(crate) const TRAILS: [(u32, &str); 5] = [(27, "SPARKLES"), (45, "HEARTS"), (65, "NOTES"), (80, "RAINBOW"), (100, "STARS")];

pub(crate) fn title(level: u32) -> &'static str {
    TITLES.iter().rev().find(|t| level >= t.0).map_or(TITLES[0].1, |t| t.1)
}

/// Trail `t` (from 1) is unlocked at this level.
pub(crate) fn has_trail(level: u32, t: usize) -> bool {
    t >= 1 && TRAILS.get(t - 1).is_some_and(|tr| level >= tr.0)
}

/// The trail actually shown: one not unlocked (yet) is not.
pub(crate) fn worn_trail(t: usize, level: u32) -> usize {
    if has_trail(level, t) { t } else { 0 }
}

/// Everything a level brings, in words ("the pirate hat", "fairy lights for the room" ...).
pub(crate) fn brings(level: u32) -> Vec<String> {
    let mut v = Vec::new();
    for h in wardrobe::HATS.iter().skip(1).filter(|h| h.level == level) {
        v.push(format!("the {} hat", h.name.to_lowercase()));
    }
    for (what, at) in garden::ROOM {
        if at == level {
            v.push(format!("{} for my room", what.to_lowercase()));
        }
    }
    for (at, name) in TRAILS {
        if at == level {
            v.push(format!("a trail of {}", name.to_lowercase()));
        }
    }
    for (at, name) in TITLES.iter().skip(1) {
        if *at == level {
            v.push(format!("the title {}", name));
        }
    }
    v
}

/// The next level that brings something, and what (the first thing, in capitals for the hub).
pub(crate) fn next(level: u32) -> Option<(u32, String)> {
    (level + 1..=MAX).find_map(|l| brings(l).into_iter().next().map(|w| (l, w.to_uppercase())))
}

/// How big the party is: 2 for 25, 50, 75 and 100, 1 for the other tens, else 0.
pub(crate) fn milestone(level: u32) -> u8 {
    if level % 25 == 0 {
        2
    } else if level % 10 == 0 {
        1
    } else {
        0
    }
}

/// What a level that brings nothing new gives instead.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Surprise {
    Treat,     // something to eat drops in
    Flower,    // a flower for the shelf
    Dance,     // a little dance
    Fireworks, // rings of sparks
}

/// The surprise for a level, the same each time, so they take turns.
pub(crate) fn surprise(level: u32) -> Surprise {
    [Surprise::Treat, Surprise::Flower, Surprise::Dance, Surprise::Fireworks][(level % 4) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_and_trails_come_in_order_and_end_at_level_100() {
        assert!(TITLES.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(TRAILS.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(title(1), "HATCHLING");
        assert_eq!(title(22), "PAL");
        assert_eq!(title(99), "MYTHIC");
        assert_eq!(title(MAX), "LEGEND");
        assert_eq!(TRAILS.last().unwrap().0, MAX);
    }

    #[test]
    fn a_trail_is_shown_only_once_unlocked() {
        assert_eq!(worn_trail(1, 26), 0);
        assert_eq!(worn_trail(1, 27), 1);
        assert_eq!(worn_trail(5, 99), 0);
        assert_eq!(worn_trail(5, 100), 5);
        assert_eq!(worn_trail(0, 100), 0);
        assert_eq!(worn_trail(9, 100), 0);
    }

    #[test]
    fn there_is_always_something_to_look_forward_to_until_100() {
        // from level 20 on, something new comes at least every six levels
        let mut last = 20;
        for l in 21..=MAX {
            if !brings(l).is_empty() {
                assert!(l - last <= 6, "nothing between {last} and {l}");
                last = l;
            }
        }
        assert_eq!(last, MAX);
        assert!(brings(MAX).len() >= 3, "level 100 is a big one: {:?}", brings(MAX));
        assert_eq!(next(MAX), None);
        assert_eq!(next(22).map(|n| n.0), Some(23));
        let (at, what) = next(99).unwrap();
        assert_eq!(at, 100);
        assert!(what.contains("LEGEND"), "{what}");
    }

    #[test]
    fn parties_on_round_levels_and_surprises_take_turns() {
        assert_eq!((milestone(25), milestone(50), milestone(100), milestone(30), milestone(31)), (2, 2, 2, 1, 0));
        let four: Vec<Surprise> = (40..44).map(surprise).collect();
        for s in [Surprise::Treat, Surprise::Flower, Surprise::Dance, Surprise::Fireworks] {
            assert!(four.contains(&s));
        }
    }
}
