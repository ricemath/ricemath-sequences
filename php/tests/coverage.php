<?php

declare(strict_types=1);

// Coverage: each function of the C headers needs a call in php/src/ or a line in
// php/not-in-this-package.tsv. The names come from the headers when the test runs.
// The second part calls the functions that the replay table does not have.

require __DIR__ . '/check.php';

use RiceMath\Sequences\Sequences as S;

/**
 * Return the function names that a C header declares (without the prefix rm_sequences_).
 *
 * @return list<string>
 */
function headerNames(string $header): array
{
    $text = (string) preg_replace('~/\*.*?\*/~s', '', $header);
    preg_match_all('/^(?:int32_t|const char \*)\s*rm_sequences_(\w+)\(/m', $text, $m);
    return array_values(array_unique($m[1]));
}

/**
 * Return the names that have neither a call in the source nor a line in the list.
 *
 * @param list<string> $names
 * @param array<string, string> $reasons name => reason of the tsv file
 * @return list<string>
 */
function uncovered(array $names, string $source, array $reasons): array
{
    $bad = [];
    foreach ($names as $name) {
        $called = preg_match('/[\'>]rm_sequences_' . preg_quote($name, '/') . '\b/', $source) === 1;
        if (!$called && !isset($reasons[$name])) {
            $bad[] = $name;
        }
    }
    return $bad;
}

$root = dirname(__DIR__, 2);
$names = headerNames((string) file_get_contents($root . '/capi/include/ricemath_sequences.h'));
check($names !== [], 'the headers have no function name');

$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file);
}
$reasons = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', 'bad line in not-in-this-package.tsv: ' . $line);
    $reasons[preg_replace('/^rm_sequences_/', '', $parts[0])] = $parts[1] ?? '';
}
foreach (array_keys($reasons) as $name) {
    check(in_array($name, $names, true), 'not-in-this-package.tsv names a function that is not in the headers: ' . $name);
}
foreach (uncovered($names, $source, $reasons) as $name) {
    check(false, 'function with no PHP call and no line in not-in-this-package.tsv: rm_sequences_' . $name);
}
// The check must find a function that has no call and no reason, and name it.
checkSame(['made_up_function'], uncovered(['totient', 'made_up_function'], $source, $reasons), 'coverage finds a missing call');
echo count($names) . ' functions in the headers, ' . count($reasons) . " not in this package\n";

// Known values of the functions that the replay table does not have.
foreach ([0, 1, 5, 15, 20] as $n) {
    checkSame((string) S::motzkin($n), S::motzkinU128($n), "motzkinU128($n)");
    checkSame((string) S::schroederLarge($n), S::schroederLargeU128($n), "schroederLargeU128($n)");
    checkSame((string) S::schroederSmall($n), S::schroederSmallU128($n), "schroederSmallU128($n)");
}
foreach ([0, 1, 10, 15] as $n) {
    checkSame((string) S::zigzag($n), S::zigzagU128($n), "zigzagU128($n)");
    checkSame(2 * ($n + 1), S::zigzagWorkLen($n), "zigzagWorkLen($n)");
}
checkSame('-691/2730', (string) S::bernoulli(12), 'bernoulli(12)');
checkSame('-155', S::genocchi(10), 'genocchi(10)');
checkSame(168, S::primeCount(1000), 'primeCount(1000)');
checkSame(true, S::primeCountWorkLen(1000) > 0, 'primeCountWorkLen(1000)');
checkSame('probable prime', S::isPrimeU128('170141183460469231731687303715884105727'), 'isPrimeU128(2^127-1)');
checkSame('prime', S::isPrimeU128(97), 'isPrimeU128(97)');
checkSame('composite', S::isPrimeU128('170141183460469231731687303715884105729'), 'isPrimeU128(2^127+1)');
$f = S::factor(360);
checkSame([[2, 3], [3, 2], [5, 1]], array_map(static fn ($x) => [$x->prime, $x->exponent], $f), 'factor(360)');
checkSame(30, S::radical(360), 'radical(360)');
$big = S::factorU128('340282366920938463463374607431768211455');
checkSame('1', $big->rest, 'factorU128 rest');
checkSame(true, count($big->factors) >= 8, 'factorU128 count');
check(abs(S::abcQuality(1, 8, 9) - log(9) / log(6)) < 1e-12, 'abcQuality(1, 8, 9)');
check(S::version() !== '', 'version is not empty');
$above = S::nextPrime(PHP_INT_MAX);
check(is_string($above) && strlen($above) === 19 && $above > '9223372036854775807', 'a u64 result above PHP_INT_MAX is decimal text');
checkSame($above, S::nextPrime((string) PHP_INT_MAX), 'a decimal text argument gives the same result');

finish('coverage');
