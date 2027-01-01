//! Runtime reference table for the native Blood sequence modules.
use ricemath_sequences::{
    Error, Uint, berlekamp_massey, distinct_partitions_into, partitions_into,
};
use std::io::{self, Write};

// Source inputs only; every expected result comes from the Rust library at runtime.
const MASSEY_CASES: &[(&[u64], u64, usize, usize)] = &[
    (&[], 1_000_000_007, 0, 2),
    (&[0, 0, 0, 0, 0, 0], 1_000_000_007, 6, 14),
    (
        &[0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89],
        1_000_000_007,
        12,
        26,
    ),
    (&[1, 2, 4, 8, 16, 32], 37, 6, 14),
    (
        &[0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1],
        2,
        20,
        42,
    ),
    (
        &[
            414_706_694,
            703_443_162,
            687_251_303,
            380_478_324,
            146_188_314,
            871_575_018,
            713_173_166,
            998_024_394,
            736_744_502,
            584_879_370,
            432_528_483,
            311_586_912,
            103_599_047,
            144_655_568,
            365_871_616,
            52_530_393,
            241_200_271,
            691_489_629,
            748_683_704,
            429_380_456,
        ],
        1_000_000_007,
        20,
        42,
    ),
    (
        &[
            93, 28, 7, 6, 21, 67, 58, 78, 66, 26, 12, 88, 12, 26, 16, 49, 13, 91, 92, 83, 55, 25,
            72, 60, 65, 54, 55, 33, 5, 65,
        ],
        97,
        30,
        62,
    ),
    (
        &[1, 1, 2, 3, 5, 8, 13, 21],
        18_446_744_073_709_551_557,
        8,
        18,
    ),
    (
        &[
            0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610, 987, 1597, 2584, 4181,
            6765, 10_946, 17_711, 28_657, 46_368, 75_025, 121_393, 196_418, 317_811, 514_229,
            832_040, 1_346_269, 2_178_309, 3_524_578, 5_702_887, 9_227_465, 14_930_352, 24_157_817,
            39_088_169, 63_245_986,
        ],
        2_305_843_009_213_693_951,
        40,
        82,
    ),
    (&[1, 2, 3], 4, 3, 8),
    (&[1, 2, 99], 97, 3, 8),
    (&[1, 2, 3, 4], 97, 3, 10),
    (&[1, 2, 3, 4], 97, 4, 9),
    (&[], 2, 0, 2),
    (&[0, 0, 0], 2, 3, 8),
    (&[0, 0, 1], 2, 3, 8),
    (&[2, 0], 4, 0, 0),
    (&[2, 0], 2, 0, 0),
    (&[1, 0], 2, 1, 0),
    (&[1, 0], 2, 2, 5),
    (&[], 2, 0, 1),
    (
        &[18_446_744_073_709_551_556, 1, 18_446_744_073_709_551_556, 1],
        18_446_744_073_709_551_557,
        4,
        10,
    ),
    (
        &[
            0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610, 987, 1597, 2584, 4181,
            6765, 10_946, 17_711, 28_657, 46_368, 75_025, 121_393, 196_418, 317_811, 514_229,
        ],
        1_000_000_007,
        30,
        62,
    ),
    (
        &[
            1, 2, 4, 8, 16, 32, 64, 27, 54, 7, 14, 28, 56, 11, 22, 44, 88, 75, 49, 98,
        ],
        101,
        20,
        42,
    ),
    (
        &[
            35, 26, 67, 85, 3, 64, 34, 9, 69, 22, 96, 93, 42, 48, 53, 41, 31, 55, 75, 27,
        ],
        97,
        20,
        42,
    ),
    (
        &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        2,
        20,
        42,
    ),
];

fn list<T: core::fmt::Display>(xs: &[T]) -> String {
    format!(
        "[{}]",
        xs.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn partition_rows<T: Uint + core::fmt::Display>(
    output: &mut impl Write,
    name: &str,
    lengths: &[usize],
    fill: fn(&mut [T]) -> Result<(), Error>,
) -> io::Result<()> {
    for &length in lengths {
        let mut out = vec![T::default(); length];
        let result = match fill(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "{name}\t{length}\t{result}")?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut output = io::BufWriter::new(io::stdout().lock());
    for &(seq, p, out_len, work_len) in MASSEY_CASES {
        let mut out = vec![0_u64; out_len];
        let mut work = vec![0_u64; work_len];
        let result = match berlekamp_massey(seq, p, &mut out, &mut work) {
            Ok(length) => format!(
                "{length};{}",
                list(
                    out.get(..length)
                        .ok_or_else(|| io::Error::other("invalid recurrence length"))?
                )
            ),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t{p}\t{out_len}\t{work_len}\t{result}",
            list(seq)
        )?;
    }
    partition_rows::<u64>(
        &mut output,
        "partitions_into",
        &[0, 1, 2, 10, 100, 417, 418, 1459, 1460, 6, 17, 400, 416],
        partitions_into,
    )?;
    partition_rows::<u128>(
        &mut output,
        "partitions_into_u128",
        &[0, 1, 2, 10, 100, 417, 418, 1459, 1460, 6, 17, 400, 416],
        partitions_into,
    )?;
    partition_rows::<u64>(
        &mut output,
        "distinct_partitions_into",
        &[0, 1, 2, 10, 100, 792, 793, 2822, 2823, 6, 17, 400, 416, 417],
        distinct_partitions_into,
    )?;
    partition_rows::<u128>(
        &mut output,
        "distinct_partitions_into_u128",
        &[0, 1, 2, 10, 100, 792, 793, 2822, 2823, 6, 17, 400, 416, 417],
        distinct_partitions_into,
    )?;
    for (name, error) in [
        (
            "InvalidInput",
            Error::InvalidInput {
                name: "n",
                reason: "r",
            },
        ),
        ("Overflow", Error::Overflow { reason: "r" }),
        ("NoValue", Error::NoValue { reason: "r" }),
    ] {
        writeln!(output, "error\t{name}\t{error}")?;
    }
    output.flush()
}
