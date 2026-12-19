use std::fmt::{self, Display, Formatter};
use std::fs::File;
use std::io::{BufWriter, Write};

use ahash::AHashMap;
use aoc_common::{TryFromStr, TryParse};
use aoc_meta::Problem;
use eyre::{OptionExt, Report, Result};
use petgraph::prelude::*;
use petgraph::visit::Reversed;

pub const LAVA_FLOWS: Problem = Problem::solved(
    &|input| {
        input
            .try_parse::<Instructions2>()?
            .coordinates_of("SHOVEL")
            .ok_or_eyre("no coordinates for \"SHOVEL\"")
    },
    &|input| {
        let mut inst = input.try_parse::<Instructions2>()?;
        inst.normalize();
        let f = File::create("points.csv")?;
        let mut writer = BufWriter::new(f);
        writeln!(&mut writer, "name,x,y")?;

        let mut unresolved = 0;
        for (&name, &idx) in inst.nodes.iter() {
            let Some(Coordinates(x, y)) = inst.g[idx] else {
                unresolved += 1;
                continue;
            };

            writeln!(&mut writer, "{name},{x},{y}")?;
        }

        writer.flush()?;
        eprintln!("{unresolved} unresolved");
        Ok::<_, Report>("points.csv")
    },
);

#[derive(Debug, PartialEq, Eq)]
enum Edge {
    /// Indicates that the target node can be computed by applying the contained offset to the source node.
    Relative { x: isize, y: isize },
    /// Indicates that the target node can be computed by finding the midpoint between the source node and `opposite`.
    Between { opposite: NodeIndex<u16> },
    /// Indicates that the target node can be computed by doubling the distance between the source node and `midpoint`.
    Double { midpoint: NodeIndex<u16> },
    /// Indicates that the target node can be computed by reflecting `inverse` across the source node.
    Mirror { inverse: NodeIndex<u16> },
}

#[derive(Debug)]
struct Instructions2<'a> {
    g: DiGraph<Option<Coordinates>, Edge, u16>,
    nodes: AHashMap<&'a str, NodeIndex<u16>>,
}

impl Instructions2<'_> {
    fn normalize(&mut self) {
        for idx in self.g.node_indices() {
            self.coordinates_of_idx(idx);
        }
    }

    fn coordinates_of(&mut self, point: &str) -> Option<Coordinates> {
        self.nodes
            .get(point)
            .copied()
            .and_then(|idx| self.coordinates_of_idx(idx))
    }

    fn coordinates_of_idx(&mut self, point: NodeIndex<u16>) -> Option<Coordinates> {
        if let Some(coords) = self.g[point] {
            // Node already has coordinates
            return Some(coords);
        };

        let mut bfs = Bfs::new(&self.g, point);
        while let Some(idx) = bfs.next(Reversed(&self.g)) {
            let Some(coords) = self.g[idx] else {
                continue;
            };

            let mut edges = self.g.neighbors(idx).detach();
            while let Some((edge, target)) = edges.next(&self.g) {
                if self.g[target].is_some() {
                    continue;
                };

                match self.g[edge] {
                    Edge::Relative { x, y } => self.g[target] = Some(coords.offset(x, y)),
                    Edge::Between { opposite } => {
                        let Some(opposite_coords) = self.g[opposite] else {
                            continue;
                        };

                        self.g[target] = Some(coords.between(opposite_coords))
                    }
                    Edge::Double { midpoint } => {
                        let Some(midpoint_coords) = self.g[midpoint] else {
                            continue;
                        };

                        self.g[target] = Some(coords.double(midpoint_coords));
                    }
                    Edge::Mirror { inverse } => {
                        let Some(inverse_coords) = self.g[inverse] else {
                            continue;
                        };

                        self.g[target] = Some(coords.mirror(inverse_coords));
                    }
                };

                if target == point {
                    // We just set the coordinates here, otherwise we continue'd
                    return self.g[target];
                }

                bfs.stack.push_back(target);
            }
        }

        self.g[point]
    }
}

impl<'a> TryFromStr<'a> for Instructions2<'a> {
    type Err = Report;

    fn try_from_str(s: &'a str) -> Result<Self> {
        s.lines().map(Point::try_from_str).collect()
    }
}

impl<'a> FromIterator<Point<'a>> for Instructions2<'a> {
    fn from_iter<I: IntoIterator<Item = Point<'a>>>(iter: I) -> Self {
        let mut nodes = AHashMap::default();
        let mut g = Graph::default();

        let mut get_or_insert_node = |g: &mut DiGraph<Option<Coordinates>, Edge, u16>,
                                      name: &'a str| {
            *nodes.entry(name).or_insert_with(|| g.add_node(None))
        };

        for p in iter {
            let idx = get_or_insert_node(&mut g, p.name);

            match p.position {
                Position::Absolute(coords) => g[idx] = Some(coords),
                Position::Offset {
                    from,
                    distance: (x, y),
                } => {
                    let from_idx = get_or_insert_node(&mut g, from);
                    g.add_edge(from_idx, idx, Edge::Relative { x, y });
                    g.add_edge(idx, from_idx, Edge::Relative { x: -x, y: -y });
                }
                Position::Between(a, b) => {
                    let a_idx = get_or_insert_node(&mut g, a);
                    let b_idx = get_or_insert_node(&mut g, b);

                    g.add_edge(a_idx, b_idx, Edge::Double { midpoint: idx });
                    g.add_edge(b_idx, a_idx, Edge::Double { midpoint: idx });

                    g.add_edge(a_idx, idx, Edge::Between { opposite: b_idx });
                    g.add_edge(b_idx, idx, Edge::Between { opposite: a_idx });

                    g.add_edge(idx, a_idx, Edge::Mirror { inverse: b_idx });
                    g.add_edge(idx, b_idx, Edge::Mirror { inverse: a_idx });
                }
            }
        }

        Self { g, nodes }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Position<'a> {
    Absolute(Coordinates),
    Offset {
        from: &'a str,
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
                from: to,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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

    fn double(self, midpoint: Coordinates) -> Self {
        let diff_x = midpoint.0 - self.0;
        let diff_y = midpoint.1 - self.1;

        Self(self.0 + diff_x * 2, self.1 + diff_y * 2)
    }

    fn mirror(self, inverse: Coordinates) -> Self {
        inverse.double(self)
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
        .try_parse::<Instructions2>()
        .unwrap()
        .coordinates_of("SHOVEL")
        .unwrap();

    assert_eq!(expected, actual);
}
