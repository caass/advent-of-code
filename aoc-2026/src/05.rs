use std::collections::VecDeque;
use std::str::FromStr;

use aoc_meta::Problem;
use deranged::RangedU8;
use eyre::{Report, Result, eyre};
use nohash_hasher::IntSet;
use winnow::{
    combinator::{alt, delimited, preceded, separated_pair},
    prelude::*,
    stream::AsChar,
    token::one_of,
};

pub const RHYTHMIC_FACTORY: Problem = Problem::solved(
    &|input| {
        input
            .parse::<Microwave>()
            .map(|m| m.reachable_in_presses(3).into_iter().sum::<usize>())
    },
    &|input| {
        input
            .parse::<Microwave>()
            .map(|m| m.reachable_with_max_digits(4).into_iter().sum::<usize>())
    },
);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Microwave(Vec<Button>);

impl Microwave {
    fn reachable_with_max_digits(&self, digits: u32) -> IntSet<usize> {
        let mut queue = VecDeque::new();
        let mut found = IntSet::default();

        queue.push_back(0);
        found.insert(0);
        let limit = 10usize.pow(digits);

        while let Some(n) = queue.pop_front() {
            for k in self.0.iter().map(|b| b.apply(n)) {
                if k < limit && found.insert(k) {
                    queue.push_back(k);
                }
            }
        }

        found
    }

    fn reachable_in_presses(&self, presses: usize) -> IntSet<usize> {
        let mut queue = VecDeque::new();
        let mut found = IntSet::default();

        queue.push_back((0, 0));
        found.insert(0);

        while let Some((n, p)) = queue.pop_front() {
            if p < presses {
                for k in self.0.iter().map(|b| b.apply(n)) {
                    if found.insert(k) {
                        queue.push_back((k, p + 1));
                    }
                }
            }
        }

        found
    }
}

impl FromStr for Microwave {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self> {
        s.split_whitespace().map(Button::from_str).collect()
    }
}

impl FromIterator<Button> for Microwave {
    fn from_iter<I: IntoIterator<Item = Button>>(iter: I) -> Self {
        Self(Vec::from_iter(iter))
    }
}

type Digit = RangedU8<0, 9>;
type NonZeroDigit = RangedU8<1, 9>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(Digit),
    Multiply(Digit),
    Divide(NonZeroDigit),
    Swap { from: Digit, to: Digit },
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, mut timer: usize) -> usize {
        match *self {
            Button::Append(n) => 10 * timer + usize::from(n.get()),
            Button::Multiply(n) => usize::from(n.get()) * timer,
            Button::Divide(n) => timer / usize::from(n.get()),
            Button::Swap { from, to } => {
                let from: usize = from.get().into();
                let to: usize = to.get().into();

                let mut out = 0;
                let mut place = 0;
                let mut hasnt_run_yet = true;

                while hasnt_run_yet || timer > 0 {
                    let n = timer % 10;
                    out += 10usize.pow(place) * if n == from { to } else { n };

                    timer /= 10;
                    place += 1;
                    hasnt_run_yet = false;
                }

                out
            }
            Button::Octal => {
                let mut out = 0;
                let mut place = 0;

                while timer > 0 {
                    out += 10usize.pow(place) * (timer % 8);
                    timer /= 8;
                    place += 1;
                }

                out
            }
            Button::Backspace => timer / 10,
        }
    }
}

impl FromStr for Button {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self> {
        fancy_button.parse(s).map_err(|e| eyre!("{e}"))
    }
}

fn fancy_button(input: &mut &str) -> winnow::Result<Button> {
    delimited(
        '[',
        alt((
            "bksp".map(|_| Button::Backspace),
            "oct".map(|_| Button::Octal),
            preceded('*', digit.map(Button::Multiply)),
            preceded('/', digit.map(Button::Divide)),
            separated_pair(digit, "->", digit).map(|(from, to)| Button::Swap { from, to }),
            digit.map(Button::Append),
        )),
        ']',
    )
    .parse_next(input)
}

fn digit<const MIN: u8, const MAX: u8>(
    input: &mut &str,
) -> winnow::Result<deranged::RangedU8<MIN, MAX>> {
    one_of(AsChar::is_dec_digit)
        .try_map(|ch: char| {
            // Unwrap: because AsChar::is_dec_digit passed, we know this is a digit
            let n = ch.to_digit(10).unwrap() as u8;
            RangedU8::try_from(n)
        })
        .parse_next(input)
}

#[test]
fn example() {
    use pretty_assertions::assert_eq;

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    let expected_microwave = Microwave(vec![
        Button::Append(RangedU8::new_static::<9>()),
        Button::Multiply(RangedU8::new_static::<9>()),
        Button::Divide(RangedU8::new_static::<2>()),
        Button::Swap {
            from: RangedU8::new_static::<1>(),
            to: RangedU8::new_static::<9>(),
        },
        Button::Octal,
        Button::Backspace,
    ]);
    let actual_microwave = Microwave::from_str(INPUT).unwrap();
    assert_eq!(expected_microwave, actual_microwave);

    let expected_reachable_in_3 = IntSet::from_iter([
        0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
    ]);
    let actual_reachable_in_3 = actual_microwave.reachable_in_presses(3);

    assert_eq!(expected_reachable_in_3, actual_reachable_in_3);

    let expected_sum_after_3 = 4268usize;
    let actual_sum_after_3 = actual_reachable_in_3.into_iter().sum();

    assert_eq!(expected_sum_after_3, actual_sum_after_3);

    let expected_sum_with_four_digits = 35332647usize;
    let actual_sum_with_four_digits = actual_microwave
        .reachable_with_max_digits(4)
        .into_iter()
        .sum();

    assert_eq!(expected_sum_with_four_digits, actual_sum_with_four_digits);
}
