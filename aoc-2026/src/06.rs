use std::fmt::{self, Formatter};
use std::str::FromStr;
use std::{fmt::Display, num::ParseIntError};

use aoc_meta::Problem;
use eyre::{OptionExt, Report, Result};
use nohash_hasher::IntMap;
use petgraph::csr::IndexType;
use petgraph::prelude::*;

pub const OBSCURED_AIRFIELD: Problem = Problem::solved(
    &|input| input.parse::<InstructionManual>()?.center(),
    &|input| {
        input
            .parse::<InstructionManual>()?
            .orient((47, 30), (29, 59), (56, 35))
            .coordinates_of(2026)
    },
);

#[derive(Debug, Clone)]
struct InstructionManual(UnGraph<(), (), u16>);

impl InstructionManual {
    fn center(&self) -> Result<usize> {
        let g = &self.0;

        // the strategy here is to find 3 corners (i.e. nodes which have only 2 connecting edges),
        // and then find the node which is equidistant from all three corners.
        g.node_indices()
            .filter(|&n| g.edges(n).count() == 2)
            .take(3)
            .map(|corner| distances_from(corner, g))
            .reduce(|mut a, b| {
                a.retain(|idx, distance| b.get(idx) == Some(distance));
                a
            })
            .ok_or_eyre("no corners")?
            .into_keys()
            .next()
            .ok_or_eyre("no lights in center")
    }

    fn orient(
        &self,
        one: impl Into<Coordinates>,
        two: impl Into<Coordinates>,
        three: impl Into<Coordinates>,
    ) -> XyInstructionManual {
        UvInstructionManual::new(self).align(one, two, three)
    }
}

impl FromStr for InstructionManual {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self> {
        s.lines().map(Instruction::from_str).collect()
    }
}

impl FromIterator<Instruction> for InstructionManual {
    fn from_iter<I: IntoIterator<Item = Instruction>>(iter: I) -> Self {
        Self(Graph::from_edges(
            iter.into_iter().flat_map(Instruction::into_connections),
        ))
    }
}

#[derive(Debug, Clone)]
struct Instruction {
    light: u16,
    connections: Vec<u16>,
}

impl Instruction {
    fn into_connections(self) -> impl Iterator<Item = (u16, u16)> {
        self.connections
            .into_iter()
            .map(move |connection| (self.light, connection))
    }
}

impl FromStr for Instruction {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self> {
        let (l, c) = s.split_once('-').ok_or_eyre("no '-' in instruction")?;

        let light = l.parse()?;
        let connections = c
            .split(',')
            .map(u16::from_str)
            .collect::<Result<_, ParseIntError>>()?;

        Ok(Self { light, connections })
    }
}

#[derive(Debug)]
struct UvInstructionManual {
    c1_distances: IntMap<usize, usize>,
    c2_distances: IntMap<usize, usize>,
    l: usize,
}

impl UvInstructionManual {
    fn new(InstructionManual(g): &InstructionManual) -> Self {
        let mut corners = g
            .node_indices()
            .filter(|&n| g.edges(n).count() == 2)
            .take(3);

        let c1 = corners.next().expect("a corner on the grid");
        let c1_distances = distances_from(c1, g);

        let (c2, l) = corners
            .map(|corner| (corner, c1_distances[&corner.index()]))
            .min_by_key(|(_, distance)| *distance)
            .expect("at least 2 corners on the grid");
        let c2_distances = distances_from(c2, g);

        UvInstructionManual {
            c1_distances,
            c2_distances,
            l,
        }
    }

    fn uv(&self, idx: NodeIndex<u16>) -> (usize, usize) {
        // the idea is that we can compute the (u, v) coordinates of any point because we know
        // that the distance dC1 from C1 is equal to u+v, and dC2 is (L - u) + v.
        //
        // Subtracting dC2 from dC1 gives us:
        //
        // dC1 - dC2           = (u + v) - ((L - u) + v)
        // dC1 - dC2           = u + v - (L - u) - v
        // dC1 - dC2           = u + v - L + u - v
        // dC1 - dC2           = 2u - L
        // dC1 - dC2 + L       = 2u
        // (dC1 - dC2 + L) / 2 = u
        //
        // After calculating `u`, it becomes trivial to determine `v`:
        //
        // dC1     = u + v
        // dC1 - u = v

        let d_c1 = self.c1_distances[&idx.index()];
        let d_c2 = self.c2_distances[&idx.index()];

        let u = (d_c1 + self.l - d_c2) / 2;
        let v = d_c1 - u;
        (u, v)
    }

    fn align(
        self,
        one: impl Into<Coordinates>,
        two: impl Into<Coordinates>,
        three: impl Into<Coordinates>,
    ) -> XyInstructionManual {
        XyInstructionManual::new(self, one, two, three)
    }
}

#[derive(Debug)]
struct XyInstructionManual {
    inner: UvInstructionManual,
    a: isize,
    b: isize,
    c: isize,
    d: isize,
    tx: isize,
    ty: isize,
}

impl XyInstructionManual {
    fn new(
        im: UvInstructionManual,
        one: impl Into<Coordinates>,
        two: impl Into<Coordinates>,
        three: impl Into<Coordinates>,
    ) -> Self {
        let one = one.into();
        let two = two.into();
        let three = three.into();

        let x1 = one.x as isize;
        let y1 = one.y as isize;
        let (u1, v1) = {
            let (u, v) = im.uv(NodeIndex::new(1));
            (u as isize, v as isize)
        };

        let x2 = two.x as isize;
        let y2 = two.y as isize;
        let (u2, v2) = {
            let (u, v) = im.uv(NodeIndex::new(2));
            (u as isize, v as isize)
        };

        let x3 = three.x as isize;
        let y3 = three.y as isize;
        let (u3, v3) = {
            let (u, v) = im.uv(NodeIndex::new(3));
            (u as isize, v as isize)
        };

        // now that we know both the (u, v) and (x, y) coordinates of lights 1, 2, and 3,
        // we can set up a function f(u, v) = (x, y) by the affine transformations:
        //
        // x = a * u + b * v + tx
        // y = c * u + d * v + ty
        //
        // Since we have three points for which we know both (u, v) and (x, y) coordinates,
        // we can set up a system of equations:
        //
        // x1 = a * u1 + b * v1 + tx    y1 = c * u1 + d * v1 + ty
        // x2 = a * u2 + b * v2 + tx    y2 = c * u2 + d * v2 + ty
        // x3 = a * u3 + b * v3 + tx    y3 = c * u3 + d * v3 + ty
        //
        // Where (xn, yn) are the coordinates of light n in (x, y) space,
        // (un, vn) are the coordinates of light n in (u, v) space,
        // a, b, c, and d are -1, 0, or 1 depending on orientation and reflection,
        // and ty and tx represent the translation of the (u,v) grid to (x,y).
        //
        // With six equations and six unknown coefficients,
        // we can solve this system to get f. The following shows how to get `b`,
        // but the process can be repeated for each of [a, b, c, d].
        //
        // Subtracting x1 from both x2 and x3 removes the tx term. We can perform the
        // equivalent operation on the y side as well to remove the ty term.
        //
        //      x2 = a * u2 + b * v2 + tx          x3 = a * u3 + b * v3 + tx
        // -    x1 = a * u1 + b * v1 + tx     -    x1 = a * u1 + b * v1 + tx
        // ---------------------------------  ---------------------------------
        // x2 - x1 = a(u2 - u1) + b(v2 - v1)  x3 - x1 = a(u3 - u1) + b(v3 - v1)
        //
        //      y2 = c * u2 + d * v2 + ty          y3 = c * u3 + d * v3 + ty
        // -    y1 = c * u1 + d * v1 + ty     -    y1 = c * u1 + d * v1 + ty
        // ---------------------------------  ---------------------------------
        // y2 - y1 = c(u2 - u1) + d(v2 - v1)  y3 - y1 = c(u3 - u1) + d(v3 - v1)
        //
        // Let's define some substitutions for our constants to simplify the equations:
        //
        // K = x2 - x1
        // M = x3 - x1
        // N = y2 - y1
        // P = y3 - y1
        // Q = u2 - u1
        // R = u3 - u1
        // S = v2 - v1
        // T = v3 - v1
        let k = x2 - x1;
        let m = x3 - x1;
        let n = y2 - y1;
        let p = y3 - y1;
        let q = u2 - u1;
        let r = u3 - u1;
        let s = v2 - v1;
        let t = v3 - v1;

        // Then our four equations become:
        //
        // K = aQ + bS               N = cQ + dS
        // M = aR + bT               P = cR + dT
        //
        // We can perform a little more algebra to get these equations in terms of the
        // unknown coefficients. Here's the example for `b`, but you can apply a similar
        // process to find the values for `a`, `c`, and `d`:
        //
        //         KR = aQR + bSR <- K * R
        // -       MQ = aQR + bQT <- M * Q
        // ----------------------------
        //    KR - MQ = bSR - bQT
        //    KR - MQ = b(SR - QT)
        // b(SR - QT) = KR - MQ
        //          b = (KR - MQ) / (SR - QT)
        //          b = (MQ - KR) / (QT - SR)
        //
        // It turns out that the denominator (QT - SR) is the determinant
        // of the 2x2 coefficient matrix formed by our four equations,
        // and it shows up in all four as the denominator, so we'll call it `det`.
        //
        // The matrices look like this:
        //
        // [ Q S ] [ a ]   [ K ]    [ Q S ] [ c ]   [ N ]
        // [ R T ] [ b ] = [ M ]    [ R T ] [ d ] = [ P ]
        //
        // Which gives determinant QT - SR;
        let det = q * t - s * r;

        // and then we can _finally_ solve for our four coefficients!
        // a = (KT - SM) / det
        // b = (QM - RK) / det
        // c = (NT - SP) / det
        // d = (QP - RN) / det
        let a = (k * t - s * m) / det;
        let b = (q * m - r * k) / det;
        let c = (n * t - s * p) / det;
        let d = (q * p - r * n) / det;

        // Whew! Finally, after calculating our coefficients, we can put our original equations in
        // terms of tx and ty, plug in the coefficients plus some values for (x, y) and (u, v),
        // and solve!
        //
        //      x = a * u + b * v + tx          y = c * u + d * v + ty
        // x - tx = a * u + b * v          y - ty = c * u + d * v
        //    -tx = a * u + b * v - x         -ty = c * u + d * v - y
        //     tx = x - a * u - b * v          ty = y - c * u - d * v
        let tx = x1 - a * u1 - b * v1;
        let ty = y1 - c * u1 - d * v1;

        Self {
            inner: im,
            a,
            b,
            c,
            d,
            tx,
            ty,
        }
    }

    fn coordinates_of(&self, idx: u16) -> Result<Coordinates> {
        let (u, v) = self.inner.uv(NodeIndex::new(idx.into()));

        let x = self.a * u as isize + self.b * v as isize + self.tx;
        let y = self.c * u as isize + self.d * v as isize + self.ty;

        let x = x.try_into()?;
        let y = y.try_into()?;

        Ok(Coordinates { x, y })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Coordinates {
    x: u16,
    y: u16,
}

impl From<(u16, u16)> for Coordinates {
    fn from((x, y): (u16, u16)) -> Self {
        Coordinates { x, y }
    }
}

impl Display for Coordinates {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

fn distances_from<Ix: IndexType>(
    light: NodeIndex<Ix>,
    instructions: &UnGraph<(), (), Ix>,
) -> IntMap<usize, usize> {
    let mut visited = IntMap::default();
    visited.reserve(instructions.node_count());
    visited.insert(light.index(), 0usize);

    let mut bfs = Bfs::new(instructions, light);
    while let Some(node) = bfs.next(&instructions) {
        let distance = *visited
            .get(&node.index())
            .expect("to have already visited node in bfs");
        for neighbor in instructions.neighbors(node) {
            visited.entry(neighbor.index()).or_insert(distance + 1);
        }
    }

    visited
}

#[test]
fn example() {
    use pretty_assertions::assert_eq;

    const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    let im = INPUT.parse::<InstructionManual>().unwrap();

    let expected_center = 6;
    let actual_center = im.center().unwrap();

    assert_eq!(expected_center, actual_center);

    let expected_coordinates: Coordinates = (12, 22).into();
    let actual_coordinates = im
        .orient((11, 20), (10, 22), (12, 20))
        .coordinates_of(7)
        .unwrap();

    assert_eq!(expected_coordinates, actual_coordinates);
}
