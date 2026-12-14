use std::fmt::{self, Display, Formatter, Write};
use std::str::FromStr;

use aoc_meta::Problem;
use eyre::{Report, Result, eyre};
use rayon::prelude::*;

pub const PERILOUS_PIER: Problem = Problem::solved(
    &|input| {
        input
            .par_lines()
            .map(|s| s.parse().map(Barcode::period))
            .try_reduce(|| 0, |a, b| Ok(a + b))
    },
    &|input| {
        input
            .lines()
            .flat_map(str::bytes)
            .map(Color::try_from_opt)
            .collect::<Result<_>>()
            .map(Barcode::period)
    },
);

#[derive(Debug)]
struct Barcode(Vec<Option<Color>>);

impl Barcode {
    fn period(self) -> usize {
        (1..self.0.len())
            .into_par_iter()
            .position_first(|end| {
                let (original_prefix, rest) = self.0.split_at(end);
                let mut prefix = original_prefix.to_vec();

                rest.chunks(end).all(|chunk| {
                    chunk
                        .iter()
                        .copied()
                        .zip(prefix.iter_mut())
                        .all(|(chunk_item, prefix_item)| {
                            chunk_item.is_none_or(|chunk_color| match *prefix_item {
                                None => {
                                    *prefix_item = Some(chunk_color);
                                    true
                                }
                                Some(prefix_color) => chunk_color == prefix_color,
                            })
                        })
                })
            })
            .map(|i| i + 1)
            .unwrap_or(self.0.len())
    }
}

impl FromStr for Barcode {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self> {
        s.bytes().map(Color::try_from_opt).collect()
    }
}

impl FromIterator<Option<Color>> for Barcode {
    fn from_iter<I: IntoIterator<Item = Option<Color>>>(iter: I) -> Self {
        Self(Vec::from_iter(iter))
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|item| f.write_char(item.map(char::from).unwrap_or('?')))
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn try_from_opt(ch: u8) -> Result<Option<Color>> {
        match ch {
            b'r' => Ok(Some(Color::Red)),
            b'o' => Ok(Some(Color::Orange)),
            b'y' => Ok(Some(Color::Yellow)),
            b'g' => Ok(Some(Color::Green)),
            b'b' => Ok(Some(Color::Blue)),
            b'v' => Ok(Some(Color::Violet)),
            b'?' => Ok(None),
            other => Err(eyre!("unknown color {}", other as char)),
        }
    }
}

impl From<Color> for char {
    fn from(color: Color) -> Self {
        match color {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }
}

impl TryFrom<u8> for Color {
    type Error = Report;

    fn try_from(ch: u8) -> Result<Self> {
        match ch {
            b'r' => Ok(Color::Red),
            b'o' => Ok(Color::Orange),
            b'y' => Ok(Color::Yellow),
            b'g' => Ok(Color::Green),
            b'b' => Ok(Color::Blue),
            b'v' => Ok(Color::Violet),
            other => Err(eyre!("Unknown color {}", other as char)),
        }
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_char((*self).into())
    }
}

#[cfg(test)]
mod test {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn rgbrgbrgbr() {
        assert_eq!(3, "rgbrgbrgbr".parse::<Barcode>().unwrap().period())
    }

    #[test]
    fn qrv() {
        assert_eq!(2, "?rv".parse::<Barcode>().unwrap().period())
    }

    #[test]
    fn oqqvqqqy() {
        assert_eq!(5, "o??v???y".parse::<Barcode>().unwrap().period())
    }

    #[test]
    fn qqbgqvqq() {
        assert_eq!(4, "??bg?v??".parse::<Barcode>().unwrap().period())
    }

    #[test]
    fn qqbqqqqq() {
        assert_eq!(1, "??b?????".parse::<Barcode>().unwrap().period())
    }

    #[test]
    fn qqq() {
        assert_eq!(1, "???".parse::<Barcode>().unwrap().period())
    }
}
