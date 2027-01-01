//! Runtime reference table for the native Blood sequence modules.
use ricemath_sequences::{
    Error, Uint, berlekamp_massey, distinct_partitions_into, partitions_into,
};
use std::io::{self, Write};

// Source inputs only; every expected result comes from the Rust library at runtime.
const MASSEY_CASES: &[(&[u64], u64, usize, usize)] = &[
    (&[], 1000000007, 0, 2),
    (&[0, 0, 0, 0, 0, 0], 1000000007, 6, 14),
    (
        &[0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89],
        1000000007,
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
            414706694, 703443162, 687251303, 380478324, 146188314, 871575018, 713173166, 998024394,
            736744502, 584879370, 432528483, 311586912, 103599047, 144655568, 365871616, 52530393,
            241200271, 691489629, 748683704, 429380456,
        ],
        1000000007,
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
    (&[1, 1, 2, 3, 5, 8, 13, 21], 18446744073709551557, 8, 18),
    (
        &[
            0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610, 987, 1597, 2584, 4181,
            6765, 10946, 17711, 28657, 46368, 75025, 121393, 196418, 317811, 514229, 832040,
            1346269, 2178309, 3524578, 5702887, 9227465, 14930352, 24157817, 39088169, 63245986,
        ],
        2305843009213693951,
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
        &[18446744073709551556, 1, 18446744073709551556, 1],
        18446744073709551557,
        4,
        10,
    ),
    (
        &[
            0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610, 987, 1597, 2584, 4181,
            6765, 10946, 17711, 28657, 46368, 75025, 121393, 196418, 317811, 514229,
        ],
        1000000007,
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
            Ok(length) => format!("{length};{}", list(&out[..length])),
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
