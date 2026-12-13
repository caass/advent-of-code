use std::{collections::hash_map, str::FromStr};

use aoc_meta::Problem;
use eyre::{Context, Report, eyre};
use nohash_hasher::IntMap;

pub const DUSTY_SHED: Problem =
    Problem::solved(&product_of_most_common_ids, &product_of_least_common_ids);

fn product_of_most_common_ids(input: &str) -> eyre::Result<usize> {
    Ok(input
        .parse::<IdCounts>()?
        .into_iter()
        .collect_most_common()
        .into_product())
}

fn product_of_least_common_ids(input: &str) -> eyre::Result<usize> {
    Ok(input
        .parse::<IdCounts>()?
        .into_iter()
        .collect_least_common()
        .into_product())
}

#[derive(Debug, Default)]
struct IdCounts(IntMap<u16, usize>);

impl FromStr for IdCounts {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut counts = IntMap::default();

        for (i, line) in s.lines().enumerate() {
            let n = line
                .parse()
                .wrap_err_with(|| eyre!("failed to parse line {} (\"{line}\") to u16", i + 1))?;
            *counts.entry(n).or_default() += 1;
        }

        Ok(Self(counts))
    }
}

#[derive(Debug)]
struct IdCountsIntoIter(hash_map::IntoIter<u16, usize>);

impl Iterator for IdCountsIntoIter {
    type Item = IdCount;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|(id, count)| IdCount { id, count })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }
}

impl ExactSizeIterator for IdCountsIntoIter {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl IntoIterator for IdCounts {
    type Item = IdCount;
    type IntoIter = IdCountsIntoIter;

    fn into_iter(self) -> Self::IntoIter {
        IdCountsIntoIter(self.0.into_iter())
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct IdCount {
    id: u16,
    count: usize,
}

#[derive(Debug)]
struct IdAccumulator {
    counts: [IdCount; 3],
    f: fn(&usize, &usize) -> bool,
}

impl IdAccumulator {
    fn new(f: fn(&usize, &usize) -> bool, initial_count: usize) -> Self {
        Self {
            counts: std::array::repeat(IdCount {
                id: 0,
                count: initial_count,
            }),
            f,
        }
    }

    fn acc(&mut self, idc: IdCount) {
        if (self.f)(&idc.count, &self.counts[0].count) {
            self.counts[2] = self.counts[1];
            self.counts[1] = self.counts[0];
            self.counts[0] = idc;
            return;
        }

        if (self.f)(&idc.count, &self.counts[1].count) {
            self.counts[2] = self.counts[1];
            self.counts[1] = idc;
            return;
        }

        if (self.f)(&idc.count, &self.counts[2].count) {
            self.counts[2] = idc;
        }
    }

    fn into_product(self) -> usize {
        self.counts
            .into_iter()
            .map(|IdCount { id, .. }| usize::from(id))
            .product()
    }

    fn most_common() -> Self {
        Self::new(usize::gt, 0)
    }

    fn least_common() -> Self {
        Self::new(usize::lt, usize::MAX)
    }
}

trait IdCountIterator: Iterator<Item = IdCount> + Sized {
    fn collect_least_common(self) -> IdAccumulator {
        self.fold(IdAccumulator::least_common(), |mut acc, idc| {
            acc.acc(idc);
            acc
        })
    }

    fn collect_most_common(self) -> IdAccumulator {
        self.fold(IdAccumulator::most_common(), |mut acc, idc| {
            acc.acc(idc);
            acc
        })
    }
}

impl<I: Iterator<Item = IdCount>> IdCountIterator for I {}

#[test]
fn example() {
    use pretty_assertions::assert_eq;

    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    let expected_most_common = 186276usize;
    let actual_most_common = product_of_most_common_ids(INPUT).unwrap();

    assert_eq!(expected_most_common, actual_most_common);

    let expected_least_common = 193050usize;
    let actual_least_common = product_of_least_common_ids(INPUT).unwrap();

    assert_eq!(expected_least_common, actual_least_common);
}
