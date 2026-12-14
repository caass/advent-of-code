use std::ops::{Index, IndexMut};

use aoc_meta::Problem;
use enum_iterator::Sequence;
use eyre::{Report, Result, bail};

pub const FULMINATING_FARMLAND: Problem =
    Problem::solved(&calculate_total_distance, &calculate_maximum_distance);

fn calculate_total_distance(input: &str) -> Result<usize> {
    debug_assert!(input.is_ascii());

    let mut current = Waypoint::Red;
    let mut distance = 0;

    for &ch in input.as_bytes() {
        let next = Waypoint::try_from(ch)?;

        distance += current.distance_to(next);
        current = next
    }

    Ok(distance)
}

fn calculate_maximum_distance(input: &str) -> Result<usize> {
    debug_assert!(input.is_ascii());

    input
        .as_bytes()
        .iter()
        .copied()
        .map(Waypoint::try_from)
        .collect::<Result<_>>()
        .map(UnorderedWaypoints::max_distance)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Sequence)]
#[repr(i8)]
enum Waypoint {
    #[default]
    Red = 0,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const fn distance_to(self, destination: Waypoint) -> usize {
        let dest = destination as i8;
        let start = self as i8;

        match (dest - start).rem_euclid(6) {
            0 => 6,
            distance => {
                debug_assert!(distance.is_positive());
                distance as usize
            }
        }
    }
}

impl TryFrom<u8> for Waypoint {
    type Error = Report;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'r' => Waypoint::Red,
            b'o' => Waypoint::Orange,
            b'y' => Waypoint::Yellow,
            b'g' => Waypoint::Green,
            b'b' => Waypoint::Blue,
            b'v' => Waypoint::Violet,
            other => bail!("unknown waypoint '{}'", other as char),
        })
    }
}

#[derive(Debug, Default)]
struct UnorderedWaypoints([usize; 6]);

impl UnorderedWaypoints {
    fn push(&mut self, wp: Waypoint) {
        self[wp] += 1;
    }

    fn max_distance(self) -> usize {
        let first_distance = if self[Waypoint::Red] > 0 { 6 } else { 0 };

        let mut inter_color_distance = 0;
        let mut last_color = Waypoint::Red;

        for color in enum_iterator::reverse_all().take(enum_iterator::cardinality::<Waypoint>() - 1)
        {
            if self[color] > 0 {
                inter_color_distance += last_color.distance_to(color);
                last_color = color;
            }
        }

        let intra_color_distance = 6
            * (self[Waypoint::Red].saturating_sub(1)
                + self[Waypoint::Orange].saturating_sub(1)
                + self[Waypoint::Yellow].saturating_sub(1)
                + self[Waypoint::Green].saturating_sub(1)
                + self[Waypoint::Blue].saturating_sub(1)
                + self[Waypoint::Violet].saturating_sub(1));

        inter_color_distance + intra_color_distance + first_distance
    }
}

impl Index<Waypoint> for UnorderedWaypoints {
    type Output = usize;

    fn index(&self, wp: Waypoint) -> &Self::Output {
        &self.0[wp as i8 as usize]
    }
}

impl IndexMut<Waypoint> for UnorderedWaypoints {
    fn index_mut(&mut self, wp: Waypoint) -> &mut Self::Output {
        &mut self.0[wp as i8 as usize]
    }
}

impl FromIterator<Waypoint> for UnorderedWaypoints {
    fn from_iter<I: IntoIterator<Item = Waypoint>>(iter: I) -> Self {
        let mut uwp = UnorderedWaypoints::default();
        for wp in iter {
            uwp.push(wp);
        }

        uwp
    }
}

#[cfg(test)]
mod test {
    mod part1 {
        use pretty_assertions::assert_eq;

        use super::super::calculate_total_distance;

        #[test]
        fn example_obbvb() {
            const INPUT: &str = "obbvb";

            let expected = 16;
            let actual = calculate_total_distance(INPUT).unwrap();

            assert_eq!(expected, actual);
        }

        #[test]
        fn example_roygbv() {
            const INPUT: &str = "roygbv";

            let expected = 11;
            let actual = calculate_total_distance(INPUT).unwrap();

            assert_eq!(expected, actual);
        }

        #[test]
        fn example_vbgyor() {
            const INPUT: &str = "vbgyor";

            let expected = 30;
            let actual = calculate_total_distance(INPUT).unwrap();

            assert_eq!(expected, actual);
        }

        #[test]
        fn example_vvvvvv() {
            const INPUT: &str = "vvvvvv";

            let expected = 35;
            let actual = calculate_total_distance(INPUT).unwrap();

            assert_eq!(expected, actual);
        }
    }

    mod part2 {
        use pretty_assertions::assert_eq;

        use super::super::calculate_maximum_distance;

        #[test]
        fn example_rybryb() {
            const INPUT: &str = "rybryb";

            let expected = 32;
            let actual = calculate_maximum_distance(INPUT).unwrap();

            assert_eq!(expected, actual);
        }

        #[test]
        fn example_vrvbvg() {
            const INPUT: &str = "vrvbvg";

            let expected = 33;
            let actual = calculate_maximum_distance(INPUT).unwrap();

            assert_eq!(expected, actual);
        }

        #[test]
        fn example_groovyyoyo() {
            const INPUT: &str = "groovyyoyo";

            let expected = 55;
            let actual = calculate_maximum_distance(INPUT).unwrap();

            assert_eq!(expected, actual);
        }

        #[test]
        fn example_roygbvroygbvroygbv() {
            const INPUT: &str = "roygbvroygbvroygbv";

            let expected = 103;
            let actual = calculate_maximum_distance(INPUT).unwrap();

            assert_eq!(expected, actual);
        }
    }
}
