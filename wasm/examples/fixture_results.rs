//! Emits native numbered-ABI results for cross-language fixture replay.
use core::error::Error;
use ricemath_sequences_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

const FIXTURES: &str = include_str!("../../tests/fixtures/values.tsv");
// N: numeric u32, U: bitwise u64, H: bitwise u128, I: bitwise i128.
const ARGS: [&str; 38] = [
    "U",
    "U",
    "U",
    "NU",
    "U",
    "U",
    "UU",
    "N",
    "N",
    "NN",
    "NN",
    "[U]UNN",
    "N",
    "N",
    "N",
    "NU",
    "NU",
    "NU",
    "[I]NN",
    "[I]NN",
    "N",
    "N",
    "N",
    "H",
    "[I]NN",
    "[I][I]UN",
    "[U][U]UUN",
    "N",
    "N",
    "N",
    "U",
    "U",
    "U",
    "N",
    "[I]N",
    "[I]N",
    "[I]N",
    "[I]N",
];

fn scalar(text: &str, kind: char, slots: &mut Vec<f64>) -> Result<(), Box<dyn Error>> {
    match kind {
        'N' => slots.push(f64::from(text.parse::<u32>()?)),
        'U' => slots.push(f64::from_bits(text.parse()?)),
        'H' | 'I' => {
            let bytes = if kind == 'I' {
                text.parse::<i128>()?.to_le_bytes()
            } else {
                text.parse::<u128>()?.to_le_bytes()
            };
            for word in bytes.chunks_exact(8) {
                slots.push(f64::from_bits(u64::from_le_bytes(word.try_into()?)));
            }
        }
        _ => return Err("unknown argument codec".into()),
    }
    Ok(())
}

fn arguments(text: &str, schema: &str) -> Result<Vec<f64>, Box<dyn Error>> {
    let mut slots = Vec::new();
    let mut fields = text.split(';');
    let mut codecs = schema.chars();
    while let Some(kind) = codecs.next() {
        let field = fields.next().ok_or("missing argument")?;
        if kind == '[' {
            let item = codecs.next().ok_or("missing item codec")?;
            if codecs.next() != Some(']') {
                return Err("bad list codec".into());
            }
            let inner = field
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .ok_or("expected list")?;
            let values: Vec<_> = inner.split(',').filter(|s| !s.is_empty()).collect();
            slots.push(f64::from(u32::try_from(values.len())?));
            for value in values {
                scalar(value, item, &mut slots)?;
            }
        } else {
            scalar(field, kind, &mut slots)?;
        }
    }
    if fields.next().is_some() {
        return Err("extra argument".into());
    }
    Ok(slots)
}

fn bits(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|x| format!("{:016x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn type_overflow(function: usize, output: &str) -> bool {
    matches!(function, 3 | 6..=10 | 12..=16 | 20..=22 | 27 | 28)
        && output.split([';', ',', '[', ']']).any(|token| {
            token
                .parse::<u128>()
                .is_ok_and(|x| x > u128::from(u64::MAX))
        })
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    // Only the first 38 functions have rows in values.tsv; the named numbers have their own table.
    let mut seen = [false; 38];
    for line in FIXTURES.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let columns: Vec<_> = line.split('\t').collect();
        let [name, input, error, expected, _]: [&str; 5] =
            columns.try_into().map_err(|_| "bad fixture columns")?;
        let function = FUNCTION_NAMES
            .iter()
            .position(|s| s.to_bytes() == name.as_bytes())
            .ok_or("unknown fixture function")?;
        let args = arguments(input, ARGS.get(function).ok_or("missing argument schema")?)?;
        let mut results = Vec::new();
        let outcome = call(u32::try_from(function)?, &args, &mut results);
        let (status, field) = match outcome {
            Ok(()) => (0, String::new()),
            Err(Fault::Core(fault)) => {
                let detail = fault.detail();
                let bytes: Vec<_> = detail
                    .field
                    .iter()
                    .map(|c| c.to_ne_bytes()[0])
                    .take_while(|b| *b != 0)
                    .collect();
                (detail.code, String::from_utf8(bytes)?)
            }
            Err(Fault::BadCall(reason)) => {
                return Err(format!("{name}({input}): BadCall: {reason}").into());
            }
        };
        let want = if error == "-" && type_overflow(function, expected) {
            "Overflow"
        } else {
            error
        };
        let valid = match want {
            "-" => status == 0,
            "Overflow" => status == 2,
            "NoValue" => status == 3,
            _ => want
                .strip_prefix("InvalidInput:")
                .is_some_and(|name| status & 255 == 1 && field == name),
        };
        if !valid {
            return Err(
                format!("{name}({input}): expected {want}, got {status} field {field}").into(),
            );
        }
        count += 1;
        *seen.get_mut(function).ok_or("unknown function")? = true;
        let field = if field.is_empty() { "-" } else { &field };
        writeln!(
            stdout,
            "R\tf64\t{function}\t{name}\t{count}\t{}\t{}\t{status}\t{field}",
            bits(&args),
            bits(&results)
        )?;
    }
    if seen.contains(&false) {
        return Err("a function has no fixture rows".into());
    }
    writeln!(stdout, "END {count}")?;
    stdout.flush()?;
    Ok(())
}
