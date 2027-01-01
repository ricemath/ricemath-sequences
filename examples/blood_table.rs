//! Runtime reference table for the native Blood sequence modules.
use ricemath_sequences::{Error, berlekamp_massey, distinct_partitions_into, partitions_into};
use std::io::{self, Write};

fn list<T: core::fmt::Display>(xs: &[T]) -> String {
    format!(
        "[{}]",
        xs.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn main() -> io::Result<()> {
    let mut output = io::BufWriter::new(io::stdout().lock());
    {
        let seq: &[u64] = &[];
        let mut out = vec![0_u64; 0];
        let mut work = vec![0_u64; 2];
        let result = match berlekamp_massey(seq, 1000000007, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t1000000007\t0\t2\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[0, 0, 0, 0, 0, 0];
        let mut out = vec![0_u64; 6];
        let mut work = vec![0_u64; 14];
        let result = match berlekamp_massey(seq, 1000000007, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t1000000007\t6\t14\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89];
        let mut out = vec![0_u64; 12];
        let mut work = vec![0_u64; 26];
        let result = match berlekamp_massey(seq, 1000000007, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t1000000007\t12\t26\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[1, 2, 4, 8, 16, 32];
        let mut out = vec![0_u64; 6];
        let mut work = vec![0_u64; 14];
        let result = match berlekamp_massey(seq, 37, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t37\t6\t14\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1];
        let mut out = vec![0_u64; 20];
        let mut work = vec![0_u64; 42];
        let result = match berlekamp_massey(seq, 2, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t2\t20\t42\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[
            414706694, 703443162, 687251303, 380478324, 146188314, 871575018, 713173166, 998024394,
            736744502, 584879370, 432528483, 311586912, 103599047, 144655568, 365871616, 52530393,
            241200271, 691489629, 748683704, 429380456,
        ];
        let mut out = vec![0_u64; 20];
        let mut work = vec![0_u64; 42];
        let result = match berlekamp_massey(seq, 1000000007, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t1000000007\t20\t42\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[
            93, 28, 7, 6, 21, 67, 58, 78, 66, 26, 12, 88, 12, 26, 16, 49, 13, 91, 92, 83, 55, 25,
            72, 60, 65, 54, 55, 33, 5, 65,
        ];
        let mut out = vec![0_u64; 30];
        let mut work = vec![0_u64; 62];
        let result = match berlekamp_massey(seq, 97, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t97\t30\t62\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[1, 1, 2, 3, 5, 8, 13, 21];
        let mut out = vec![0_u64; 8];
        let mut work = vec![0_u64; 18];
        let result = match berlekamp_massey(seq, 18446744073709551557, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t18446744073709551557\t8\t18\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[
            0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610, 987, 1597, 2584, 4181,
            6765, 10946, 17711, 28657, 46368, 75025, 121393, 196418, 317811, 514229, 832040,
            1346269, 2178309, 3524578, 5702887, 9227465, 14930352, 24157817, 39088169, 63245986,
        ];
        let mut out = vec![0_u64; 40];
        let mut work = vec![0_u64; 82];
        let result = match berlekamp_massey(seq, 2305843009213693951, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t2305843009213693951\t40\t82\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[1, 2, 3];
        let mut out = vec![0_u64; 3];
        let mut work = vec![0_u64; 8];
        let result = match berlekamp_massey(seq, 4, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(output, "berlekamp_massey\t{}\t4\t3\t8\t{result}", list(seq))?;
    }
    {
        let seq: &[u64] = &[1, 2, 99];
        let mut out = vec![0_u64; 3];
        let mut work = vec![0_u64; 8];
        let result = match berlekamp_massey(seq, 97, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t97\t3\t8\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[1, 2, 3, 4];
        let mut out = vec![0_u64; 3];
        let mut work = vec![0_u64; 10];
        let result = match berlekamp_massey(seq, 97, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t97\t3\t10\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[1, 2, 3, 4];
        let mut out = vec![0_u64; 4];
        let mut work = vec![0_u64; 9];
        let result = match berlekamp_massey(seq, 97, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t97\t4\t9\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[];
        let mut out = vec![0_u64; 0];
        let mut work = vec![0_u64; 2];
        let result = match berlekamp_massey(seq, 2, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(output, "berlekamp_massey\t{}\t2\t0\t2\t{result}", list(seq))?;
    }
    {
        let seq: &[u64] = &[0, 0, 0];
        let mut out = vec![0_u64; 3];
        let mut work = vec![0_u64; 8];
        let result = match berlekamp_massey(seq, 2, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(output, "berlekamp_massey\t{}\t2\t3\t8\t{result}", list(seq))?;
    }
    {
        let seq: &[u64] = &[0, 0, 1];
        let mut out = vec![0_u64; 3];
        let mut work = vec![0_u64; 8];
        let result = match berlekamp_massey(seq, 2, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(output, "berlekamp_massey\t{}\t2\t3\t8\t{result}", list(seq))?;
    }
    {
        let seq: &[u64] = &[2, 0];
        let mut out = vec![0_u64; 0];
        let mut work = vec![0_u64; 0];
        let result = match berlekamp_massey(seq, 4, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(output, "berlekamp_massey\t{}\t4\t0\t0\t{result}", list(seq))?;
    }
    {
        let seq: &[u64] = &[2, 0];
        let mut out = vec![0_u64; 0];
        let mut work = vec![0_u64; 0];
        let result = match berlekamp_massey(seq, 2, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(output, "berlekamp_massey\t{}\t2\t0\t0\t{result}", list(seq))?;
    }
    {
        let seq: &[u64] = &[1, 0];
        let mut out = vec![0_u64; 1];
        let mut work = vec![0_u64; 0];
        let result = match berlekamp_massey(seq, 2, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(output, "berlekamp_massey\t{}\t2\t1\t0\t{result}", list(seq))?;
    }
    {
        let seq: &[u64] = &[1, 0];
        let mut out = vec![0_u64; 2];
        let mut work = vec![0_u64; 5];
        let result = match berlekamp_massey(seq, 2, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(output, "berlekamp_massey\t{}\t2\t2\t5\t{result}", list(seq))?;
    }
    {
        let seq: &[u64] = &[];
        let mut out = vec![0_u64; 0];
        let mut work = vec![0_u64; 1];
        let result = match berlekamp_massey(seq, 2, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(output, "berlekamp_massey\t{}\t2\t0\t1\t{result}", list(seq))?;
    }
    {
        let seq: &[u64] = &[18446744073709551556, 1, 18446744073709551556, 1];
        let mut out = vec![0_u64; 4];
        let mut work = vec![0_u64; 10];
        let result = match berlekamp_massey(seq, 18446744073709551557, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t18446744073709551557\t4\t10\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[
            0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610, 987, 1597, 2584, 4181,
            6765, 10946, 17711, 28657, 46368, 75025, 121393, 196418, 317811, 514229,
        ];
        let mut out = vec![0_u64; 30];
        let mut work = vec![0_u64; 62];
        let result = match berlekamp_massey(seq, 1000000007, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t1000000007\t30\t62\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[
            1, 2, 4, 8, 16, 32, 64, 27, 54, 7, 14, 28, 56, 11, 22, 44, 88, 75, 49, 98,
        ];
        let mut out = vec![0_u64; 20];
        let mut work = vec![0_u64; 42];
        let result = match berlekamp_massey(seq, 101, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t101\t20\t42\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[
            35, 26, 67, 85, 3, 64, 34, 9, 69, 22, 96, 93, 42, 48, 53, 41, 31, 55, 75, 27,
        ];
        let mut out = vec![0_u64; 20];
        let mut work = vec![0_u64; 42];
        let result = match berlekamp_massey(seq, 97, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t97\t20\t42\t{result}",
            list(seq)
        )?;
    }
    {
        let seq: &[u64] = &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let mut out = vec![0_u64; 20];
        let mut work = vec![0_u64; 42];
        let result = match berlekamp_massey(seq, 2, &mut out, &mut work) {
            Ok(length) => format!("{length};{}", list(&out[..length])),
            Err(error) => error.to_string(),
        };
        writeln!(
            output,
            "berlekamp_massey\t{}\t2\t20\t42\t{result}",
            list(seq)
        )?;
    }
    {
        let mut out = vec![0_u64; 0];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t0\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 1];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t1\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 2];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t2\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 10];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t10\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 100];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t100\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 417];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t417\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 418];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t418\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 1459];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t1459\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 1460];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t1460\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 6];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t6\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 17];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t17\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 400];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t400\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 416];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into\t416\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 0];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t0\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 1];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t1\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 2];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t2\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 10];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t10\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 100];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t100\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 417];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t417\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 418];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t418\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 1459];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t1459\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 1460];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t1460\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 6];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t6\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 17];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t17\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 400];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t400\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 416];
        let result = match partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "partitions_into_u128\t416\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 0];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t0\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 1];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t1\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 2];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t2\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 10];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t10\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 100];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t100\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 792];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t792\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 793];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t793\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 2822];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t2822\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 2823];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t2823\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 6];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t6\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 17];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t17\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 400];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t400\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 416];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t416\t{result}")?;
    }
    {
        let mut out = vec![0_u64; 417];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into\t417\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 0];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t0\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 1];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t1\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 2];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t2\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 10];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t10\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 100];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t100\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 792];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t792\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 793];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t793\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 2822];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t2822\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 2823];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t2823\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 6];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t6\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 17];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t17\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 400];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t400\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 416];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t416\t{result}")?;
    }
    {
        let mut out = vec![0_u128; 417];
        let result = match distinct_partitions_into(&mut out) {
            Ok(()) => list(&out),
            Err(error) => error.to_string(),
        };
        writeln!(output, "distinct_partitions_into_u128\t417\t{result}")?;
    }
    writeln!(
        output,
        "error\tInvalidInput\t{}",
        Error::InvalidInput {
            name: "n",
            reason: "r"
        }
    )?;
    writeln!(
        output,
        "error\tOverflow\t{}",
        Error::Overflow { reason: "r" }
    )?;
    writeln!(output, "error\tNoValue\t{}", Error::NoValue { reason: "r" })?;
    output.flush()
}
