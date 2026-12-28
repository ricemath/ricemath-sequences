<?php

declare(strict_types=1);

// Replays the table of exact results that the Java ReplayTest replays (default
// tests/fixtures/values.tsv). Every result is an exact integer, so the tolerance is zero.
// No function with a double result has rows in the table: abc_quality is named at the end.
// Run: php replay.php [table]

require __DIR__ . '/check.php';

use RiceMath\Sequences\ErrorKind;
use RiceMath\Sequences\Sequences as S;
use RiceMath\Sequences\SequencesException;

const U64_MAX = '18446744073709551615';
const U32_MAX = '4294967295';
const I32_MAX = '2147483647';

/** Compare two decimal texts of non-negative whole numbers: -1, 0 or 1. */
function cmpDec(string $a, string $b): int
{
    $a = ltrim($a, '0');
    $b = ltrim($b, '0');
    return strlen($a) <=> strlen($b) ?: strcmp($a, $b) <=> 0;
}

/**
 * Split the argument text at the ';' that is outside brackets.
 *
 * @return list<string>
 */
function splitArgs(string $s): array
{
    $parts = [];
    $depth = 0;
    $start = 0;
    for ($i = 0, $n = strlen($s); $i < $n; $i++) {
        $c = $s[$i];
        if ($c === '[') {
            $depth++;
        } elseif ($c === ']') {
            $depth--;
        } elseif ($c === ';' && $depth === 0) {
            $parts[] = substr($s, $start, $i - $start);
            $start = $i + 1;
        }
    }
    $parts[] = substr($s, $start);
    return $parts;
}

/**
 * Read a list like [1,2,3] as a list of decimal texts.
 *
 * @return list<string>
 */
function listOf(string $s): array
{
    $body = substr($s, 1, -1);
    return $body === '' ? [] : explode(',', $body);
}

/** Write a list in the notation of the table. */
function text(array $v): string
{
    return '[' . implode(',', $v) . ']';
}

/** Tell whether the argument texts fit the C types; a row beyond them is out of the C range. */
function inRange(string $fn, array $a): bool
{
    foreach ($a as $i => $s) {
        if (str_starts_with($s, '[') || $fn === 'fibonacci_index') {
            continue;
        }
        $u32 = match ($fn) {
            'divisor_sigma', 'polygonal', 'pyramidal', 'polygonal_index' => $i === 0,
            'catalan', 'bell', 'stirling1', 'stirling2', 'factorial', 'double_factorial',
            'subfactorial', 'fibonacci', 'lucas', 'nth_prime' => true,
            default => false,
        };
        $buffer = str_ends_with($fn, '_into') || str_ends_with($fn, 'transform')
            || ($fn === 'berlekamp_massey' && $i >= 2)
            || ($fn === 'guess_linear_recurrence' && $i >= 1)
            || (str_starts_with($fn, 'linear_recurrence_nth') && $i === count($a) - 1);
        $max = $buffer ? I32_MAX : ($u32 ? U32_MAX : U64_MAX);
        if (preg_match('/^[0-9]+$/', $s) !== 1 || cmpDec($s, $max) > 0) {
            return false;
        }
    }
    return true;
}

/** A 64-bit function must give Overflow when the exact value is above u64::MAX. */
function beyondU64(string $fn, string $want): bool
{
    if (str_ends_with($fn, 'transform') || $fn === 'guess_linear_recurrence' || $fn === 'linear_recurrence_nth') {
        return false;
    }
    foreach (preg_split('/[^0-9]+/', $want) ?: [] as $number) {
        if ($number !== '' && cmpDec($number, U64_MAX) > 0) {
            return true;
        }
    }
    return false;
}

/** Run one row; return the text of the result in the notation of the o column. */
function run(string $fn, array $a): string
{
    $i = static fn (int $k): int => (int) $a[$k];
    return match ($fn) {
        'totient' => (string) S::totient($a[0]),
        'mobius' => (string) S::mobius($a[0]),
        'divisor_count' => (string) S::divisorCount($a[0]),
        'divisor_sigma' => (string) S::divisorSigma($a[0], $a[1]),
        'omega' => (string) S::omega($a[0]),
        'big_omega' => (string) S::bigOmega($a[0]),
        'binomial' => (string) S::binomial($a[0], $a[1]),
        'catalan' => (string) S::catalan($a[0]),
        'bell' => (string) S::bell($a[0]),
        'stirling2' => (string) S::stirling2($a[0], $a[1]),
        'stirling1' => (string) S::stirling1($a[0], $a[1]),
        'factorial' => (string) S::factorial($a[0]),
        'double_factorial' => (string) S::doubleFactorial($a[0]),
        'subfactorial' => (string) S::subfactorial($a[0]),
        'polygonal' => (string) S::polygonal($a[0], $a[1]),
        'pyramidal' => (string) S::pyramidal($a[0], $a[1]),
        'polygonal_index' => (string) (S::polygonalIndex($a[0], $a[1]) ?? 'none'),
        'fibonacci' => (string) S::fibonacci($a[0]),
        'lucas' => (string) S::lucas($a[0]),
        'fibonacci_index' => (string) (S::fibonacciIndex($a[0]) ?? 'none'),
        'fibonacci_into' => text(S::fibonacciInto($i(0))),
        'partitions_into' => text(S::partitionsInto($i(0))),
        'distinct_partitions_into' => text(S::distinctPartitionsInto($i(0))),
        'primes_into' => text(S::primesInto($i(0))),
        'is_prime' => S::isPrime($a[0]) ? 'true' : 'false',
        'next_prime' => (string) S::nextPrime($a[0]),
        'prev_prime' => (string) S::prevPrime($a[0]),
        'nth_prime' => (string) S::nthPrime($a[0]),
        'binomial_transform' => text(S::binomialTransform(listOf($a[0]), $i(1))),
        'inverse_binomial_transform' => text(S::inverseBinomialTransform(listOf($a[0]), $i(1))),
        'mobius_transform' => text(S::mobiusTransform(listOf($a[0]), $i(1))),
        'inverse_mobius_transform' => text(S::inverseMobiusTransform(listOf($a[0]), $i(1))),
        'euler_transform' => text(S::eulerTransform(listOf($a[0]), $i(1), $i(2))),
        'inverse_euler_transform' => text(S::inverseEulerTransform(listOf($a[0]), $i(1), $i(2))),
        'berlekamp_massey' => (static function () use ($a, $i): string {
            $r = S::berlekampMassey(listOf($a[0]), $a[1], $i(2), $i(3));
            return count($r) . ';' . text($r);
        })(),
        'guess_linear_recurrence' => (static function () use ($a, $i): string {
            $r = S::guessLinearRecurrence(listOf($a[0]), $i(1), $i(2));
            return $r === null ? 'none' : count($r) . ';' . text($r);
        })(),
        'linear_recurrence_nth' => S::linearRecurrenceNth(listOf($a[0]), listOf($a[1]), $a[2], $i(3)),
        'linear_recurrence_nth_mod' => (string) S::linearRecurrenceNthMod(
            listOf($a[0]),
            listOf($a[1]),
            $a[2],
            $a[3],
            $i(4)
        ),
        default => throw new InvalidArgumentException('unknown function ' . $fn),
    };
}

$rows = 0;
$skipped = 0;
$seen = [];
$table = $argv[1] ?? dirname(__DIR__, 2) . '/tests/fixtures/values.tsv';
$lines = file($table, FILE_IGNORE_NEW_LINES);
if ($lines === false) {
    fwrite(STDERR, "cannot read the table $table\n");
    exit(1);
}
foreach ($lines as $number => $line) {
    if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
        continue;
    }
    $c = explode("\t", $line);
    [$fn, $argText, $error, $want] = [$c[0], $c[1], $c[2], $c[3]];
    $args = splitArgs($argText);
    if (!inRange($fn, $args)) {
        $skipped++;
        continue;
    }
    $rows++;
    $seen[$fn] = true;
    $what = 'row ' . ($number + 1) . ' ' . $fn . '(' . $argText . ')';
    try {
        $got = run($fn, $args);
    } catch (SequencesException $e) {
        if ($error === '-' && $e->kind === ErrorKind::Overflow && beyondU64($fn, $want)) {
            continue;
        }
        if ($error === 'Overflow') {
            checkSame(ErrorKind::Overflow, $e->kind, $what);
        } elseif ($error === 'NoValue') {
            checkSame(ErrorKind::NoValue, $e->kind, $what);
        } elseif (str_starts_with($error, 'InvalidInput:')) {
            checkSame(ErrorKind::InvalidInput, $e->kind, $what);
            checkSame(substr($error, strlen('InvalidInput:')), $e->field, $what . ' field');
        } else {
            check(false, $what . ': unexpected ' . $e->getMessage());
        }
        continue;
    }
    if ($error !== '-') {
        check(false, $what . ': want error ' . $error . ', got ' . $got);
        continue;
    }
    checkSame($want, $got, $what);
}
check($rows > 1500, 'too few replayed rows: ' . $rows);
echo "replayed $rows rows, $skipped beyond the C argument types; tolerance 0 (exact integers)\n";

// Name each function of the C headers that has no replay data.
$header = (string) file_get_contents(dirname(__DIR__, 2) . '/capi/include/ricemath_sequences.h');
preg_match_all('/\brm_sequences_(\w+)\(/', $header, $m);
$none = [];
foreach (array_unique($m[1]) as $name) {
    if (!isset($seen[$name]) && !in_array($name, ['error_kind', 'error_kind_name', 'version'], true)) {
        $none[] = $name;
    }
}
echo 'no replay data (the table has no row for it; its exact results are in the named tests): '
    . implode(', ', $none) . "\n";
echo "no float replay: the only double result is abc_quality, and the table has no row for it\n";
finish('replay');
