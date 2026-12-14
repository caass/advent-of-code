use std::fmt::{self, Display, Formatter, Write};
use std::str::FromStr;

use aoc_meta::Problem;
use eyre::{Report, Result, eyre};
use rayon::prelude::*;

pub const FOGGY_FOREST: Problem =
    Problem::solved(&|input| input.parse().map(Forest::squares), &|input| {
        input.parse().map(Forest::rotated_squares)
    });

#[derive(Debug, Clone)]
struct Forest(Vec<Vec<Space>>);

impl Forest {
    fn squares(self) -> usize {
        // The forest is indexed from the top-left, i.e. (0,0) is at the top left.
        // This means that in order to check every space for squarehood, we can send out tendrils
        // going down and to the right. We can also omit the bottom-right space, which will never
        // form a square with anything below it or to the right.
        (0..(self.0.len() - 1))
            .into_par_iter()
            .flat_map(|y| (0..(self.0.len() - 1)).into_par_iter().map(move |x| (y, x)))
            .filter(|&(y, x)| matches!(self.0[y][x], Space::Tree))
            .flat_map(|(y, x)| {
                let distance_to_edge = self.0.len() - usize::max(y, x);
                (1..distance_to_edge)
                    .into_par_iter()
                    .map(move |n| (y, x, n))
            })
            .filter(|&(y, x, n)| {
                matches!(self.0[y][x + n], Space::Tree)
                    && matches!(self.0[y + n][x], Space::Tree)
                    && matches!(self.0[y + n][x + n], Space::Tree)
            })
            .count()
    }

    fn rotated_squares(self) -> usize {
        // The main difference between our approach to part 1 and part 2 is that in part 2,
        // we're iterating over the top-left corners of a bounding box containing many possible
        // rotated squares. This means a couple things:
        //
        // 1. We don't get to pre-filter based on whether or not the top-left square is a tree;
        // it doesn't matter since it's just a bounding box.
        // 2. We need to split out the previous `n` offset into a pair of `(a, b)` offsets.
        //
        // In particular, `n` now refers to the side length of the bounding box.
        // This means that all valid pairs of `a` and `b` sum to `n`, i.e. the relationship
        // between them is `a + b = n`.
        //
        // Consider this example:
        //
        // ```text
        //       col 0 1 2 3 4
        // row 0     . # . . .
        // row 1     . . . . #
        // row 2     . . . . .
        // row 3     # . . . .
        // row 4     . . . # .
        // ```
        //
        // You can see in this instance, `x` and `y` are 0, `n` is 4, `a` is 1, and `b` is 3.
        // This means that for this particular rotation within this bounding box, the points given
        // which make up the square are (0, 1), (1, 4), (4, 3), and (3, 0);
        // that is, (y, x + a), (y + a, x + a + b), (y + a + b, x + b), (y + b, x).
        //
        // Perviously, we were iterating over the combination of (y, x) coordinates + side lenghts.
        // Now, we're iterating over the combination of (y, x) coordinates _times_ (a, b) pairs.
        (0..(self.0.len() - 1))
            .into_par_iter()
            .flat_map(|y| (0..(self.0.len() - 1)).into_par_iter().map(move |x| (y, x)))
            .flat_map(|(y, x)| {
                let distance_to_edge = self.0.len() - usize::max(y, x);
                (1..distance_to_edge)
                    .into_par_iter()
                    .map(move |n| (y, x, n))
            })
            .flat_map(|(y, x, n)| (1..=n).into_par_iter().map(move |a| (y, x, a, n - a)))
            .filter(|&(y, x, a, b)| {
                [
                    self.0[y][x + a],
                    self.0[y + a][x + a + b],
                    self.0[y + a + b][x + b],
                    self.0[y + b][x],
                ]
                .into_iter()
                .all(|space| matches!(space, Space::Tree))
            })
            .count()
    }
}

impl FromStr for Forest {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self> {
        debug_assert!(s.is_ascii());

        let len = s.len().isqrt();

        let mut rows = Vec::with_capacity(len);
        for line in s.lines() {
            let mut row = Vec::with_capacity(len);
            for by in line.bytes() {
                let space = by.try_into()?;
                row.push(space);
            }

            debug_assert_eq!(row.len(), len);
            rows.push(row)
        }

        debug_assert_eq!(rows.len(), len);
        Ok(Self(rows))
    }
}

impl FromIterator<Vec<Space>> for Forest {
    fn from_iter<I: IntoIterator<Item = Vec<Space>>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

impl Display for Forest {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for row in &self.0 {
            for space in row {
                Display::fmt(space, f)?;
            }

            f.write_char('\n')?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Space {
    Tree,
    Ground,
}

impl Display for Space {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_char(match *self {
            Space::Tree => '#',
            Space::Ground => '.',
        })
    }
}

impl TryFrom<u8> for Space {
    type Error = Report;

    fn try_from(value: u8) -> Result<Self> {
        match value {
            b'#' => Ok(Self::Tree),
            b'.' => Ok(Self::Ground),
            other => Err(eyre!("unknown char {}", other as char)),
        }
    }
}

#[cfg(test)]
mod test {
    mod part1 {
        use super::super::*;
        use pretty_assertions::assert_eq;

        #[test]
        fn example_1() {
            const INPUT: &str = "#...#
.....
.....
.....
#...#";

            let expected = 1;

            let f: Forest = INPUT.parse().unwrap();
            let actual = f.squares();

            assert_eq!(expected, actual);
        }

        #[test]
        fn example_2() {
            const INPUT: &str = ".#..#
.....
.....
.#..#
.....";

            let expected = 1;

            let f: Forest = INPUT.parse().unwrap();
            let actual = f.squares();

            assert_eq!(expected, actual);
        }

        #[test]
        fn example_3() {
            const INPUT: &str = ".....
.....
.##..
.##..
.....";

            let expected = 1;

            let f: Forest = INPUT.parse().unwrap();
            let actual = f.squares();

            assert_eq!(expected, actual);
        }

        #[test]
        fn example_4() {
            const INPUT: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

            let expected = 1;

            let f: Forest = INPUT.parse().unwrap();
            let actual = f.squares();

            assert_eq!(expected, actual);
        }
    }

    mod part2 {
        use pretty_assertions::assert_eq;

        use super::super::*;

        #[test]
        fn example_blah() {
            const INPUT: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

            let expected = 6;

            let f: Forest = INPUT.parse().unwrap();
            let actual = f.rotated_squares();

            assert_eq!(expected, actual);
        }
    }
}
