use std::fmt::{self, Display, Formatter};
use std::fs::File;
use std::io::{BufWriter, Write};

use ahash::AHashMap;
use aoc_common::{TryFromStr, TryParse};
use aoc_meta::Problem;
use eyre::{OptionExt, Report, Result, eyre};

pub const LAVA_FLOWS: Problem = Problem::solved(
    &|input| {
        input
            .try_parse::<Instructions>()?
            .coordinates_of("SHOVEL")?
            .ok_or_eyre("no coordinates for \"SHOVEL\"")
    },
    &|input| {
        let mut inst = input.try_parse::<Instructions>()?;
        inst.normalize();
        let f = File::create("points.csv")?;
        let mut writer = BufWriter::new(f);
        writeln!(&mut writer, "name,x,y")?;

        for (name, Coordinates(x, y)) in inst.absolute {
            writeln!(&mut writer, "{name},{x},{y}")?;
        }

        writer.flush()?;
        eprintln!("{} unresolved", inst.relative.len());
        Ok::<_, Report>("points.csv")
    },
);

#[derive(Debug, PartialEq, Eq)]
enum Position<'a> {
    Absolute(Coordinates),
    Offset {
        to: &'a str,
        distance: (isize, isize),
    },
    Between(&'a str, &'a str),
}

impl<'a> TryFromStr<'a> for Position<'a> {
    type Err = Report;

    fn try_from_str(s: &'a str) -> Result<Self> {
        if let Some(s) = s.strip_prefix("at ") {
            let (x, y) = s
                .split_once(',')
                .ok_or_eyre("expected ',' in coordinate pair")?;
            Ok(Self::Absolute(Coordinates(x.parse()?, y.parse()?)))
        } else if let Some(s) = s.strip_prefix("between ") {
            let (a, b) = s
                .split_once(" and ")
                .ok_or_eyre("expected \"and\" between two points")?;
            Ok(Self::Between(a, b))
        } else {
            let (xy, to) = s
                .split_once(" from ")
                .ok_or_eyre("expected \"from\" in offset position")?;
            let (x, y) = xy
                .split_once(',')
                .ok_or_eyre("expected ',' in coordinate pair")?;

            Ok(Self::Offset {
                to,
                distance: (x.parse()?, y.parse()?),
            })
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Point<'a> {
    name: &'a str,
    position: Position<'a>,
}

impl<'a> TryFromStr<'a> for Point<'a> {
    type Err = Report;

    fn try_from_str(s: &'a str) -> Result<Self> {
        let (name, pos) = s.split_once(" is ").ok_or_eyre("no \"is\" in point")?;
        let position = pos.try_parse()?;

        Ok(Self { name, position })
    }
}

#[derive(Debug)]
struct Instructions<'a> {
    absolute: AHashMap<&'a str, Coordinates>,
    relative: AHashMap<&'a str, Position<'a>>,
}

impl<'a> TryFromStr<'a> for Instructions<'a> {
    type Err = Report;

    fn try_from_str(s: &'a str) -> Result<Self> {
        s.lines().map(Point::try_from_str).collect()
    }
}

impl<'a> FromIterator<Point<'a>> for Instructions<'a> {
    fn from_iter<I: IntoIterator<Item = Point<'a>>>(iter: I) -> Self {
        let mut absolute = AHashMap::default();
        let mut relative = AHashMap::default();

        for Point { name, position } in iter {
            match position {
                Position::Absolute(coords) => {
                    absolute.insert(name, coords);
                }
                pos => {
                    relative.insert(name, pos);
                }
            }
        }

        Self { absolute, relative }
    }
}

impl Instructions<'_> {
    fn normalize(&mut self) {
        let mut unnormalizable = vec![];

        while let Some(&point) = self
            .relative
            .keys()
            .find(|point| !unnormalizable.contains(*point))
        {
            if self.coordinates_of(point).is_err() {
                unnormalizable.push(point);
            }
        }
    }

    fn coordinates_of(&mut self, point: &str) -> Result<Option<Coordinates>> {
        // TODO: this is kind of wasteful because it computes more than the strictly necessary
        // points. Ideally, we'd do a kind of pointer-chasing from the target point through the
        // graph of connected locations instead of just sweeping through the whole map.
        while self.relative.contains_key(point) {
            let len_before = self.relative.len();

            self.relative.retain(|name, position| match *position {
                Position::Absolute(coords) => {
                    self.absolute.insert(name, coords);
                    false
                }
                Position::Offset {
                    to,
                    distance: (x, y),
                } => {
                    let Some(&coords) = self.absolute.get(to) else {
                        return true;
                    };

                    self.absolute.insert(name, coords.offset(x, y));
                    false
                }
                Position::Between(a, b) => {
                    let Some(&a_coords) = self.absolute.get(a) else {
                        return true;
                    };

                    let Some(&b_coords) = self.absolute.get(b) else {
                        return true;
                    };

                    self.absolute.insert(name, a_coords.between(b_coords));
                    false
                }
            });

            if self.relative.len() == len_before {
                // not making any progress
                return Err(eyre!("unable to normalize \"{point}\""));
            }
        }

        Ok(self.absolute.get(point).copied())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Coordinates(isize, isize);

impl Coordinates {
    fn offset(self, x: isize, y: isize) -> Self {
        Coordinates(self.0 + x, self.1 + y)
    }

    fn between(self, other: Coordinates) -> Self {
        let x = (self.0 + other.0) / 2;
        let y = (self.1 + other.1) / 2;

        Self(x, y)
    }
}

impl Display for Coordinates {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

#[test]
fn example() {
    use pretty_assertions::assert_eq;

    const INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    let expected = Coordinates(10185, 13797);
    let actual = INPUT
        .try_parse::<Instructions>()
        .unwrap()
        .coordinates_of("SHOVEL")
        .unwrap()
        .unwrap();

    assert_eq!(expected, actual);
}
