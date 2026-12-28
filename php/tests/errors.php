<?php

declare(strict_types=1);

// Errors: the kinds, the fields of the error detail, and the checks of arguments before the call.

require __DIR__ . '/check.php';

use RiceMath\Sequences\ErrorKind;
use RiceMath\Sequences\Sequences as S;
use RiceMath\Sequences\SequencesException;

$e = checkThrows(static fn () => S::factorial(40), ErrorKind::Overflow, 'factorial(40)');
checkSame('OVERFLOW', $e?->kind->label(), 'label of the kind');
check($e !== null && str_starts_with($e->getMessage(), 'OVERFLOW: '), 'the message starts with the kind');

$e = checkThrows(static fn () => S::totient(0), ErrorKind::InvalidInput, 'totient(0)');
checkSame('n', $e?->field, 'field of totient(0)');
checkSame(1, $e?->position, 'position of totient(0)');
check($e !== null && $e->reason !== '', 'reason of totient(0)');

checkThrows(static fn () => S::polygonal(2, 5), ErrorKind::InvalidInput, 'polygonal(2, 5)');

// Arguments that the package rejects before the call.
$e = checkThrows(static fn () => S::totient(-1), ErrorKind::InvalidInput, 'negative u64');
checkSame('n', $e?->field, 'field of a negative argument');
checkThrows(static fn () => S::totient('18446744073709551616'), ErrorKind::InvalidInput, 'u64 text above the range');
checkThrows(static fn () => S::totient('12x'), ErrorKind::InvalidInput, 'u64 text that is not a number');
checkThrows(static fn () => S::factorial(4294967296), ErrorKind::InvalidInput, 'u32 above the range');
checkThrows(static fn () => S::binomialTransform(['340282366920938463463374607431768211456']), ErrorKind::InvalidInput, 'i128 above the range');
checkThrows(static fn () => S::fibonacciIndex('-1'), ErrorKind::InvalidInput, 'negative u128');
checkThrows(static fn () => S::primesInto(-1), ErrorKind::InvalidInput, 'negative length');

// A buffer that is too short is an error of the library, not a crash.
checkThrows(static fn () => S::binomialTransform([1, 2, 3], 1), ErrorKind::InvalidInput, 'output buffer too short');

// The detail fields, when the library sets them.
$e = checkThrows(static fn () => S::binomialTransform([1, 2, 3], 1), ErrorKind::InvalidInput, 'detail fields');
check($e !== null && ($e->expected === null || is_int($e->expected) || is_string($e->expected)), 'expected is a count or null');

// Limits of the 128-bit conversion.
checkSame(['170141183460469231731687303715884105727'], S::binomialTransform(['170141183460469231731687303715884105727'], 1), 'largest i128');
checkSame(['-170141183460469231731687303715884105728'], S::binomialTransform(['-170141183460469231731687303715884105728'], 1), 'smallest i128');
checkSame('18446744073709551615', (string) S::radical('18446744073709551615'), 'the u64 maximum is accepted');

// A SequencesException is a RuntimeException.
check(is_subclass_of(SequencesException::class, RuntimeException::class), 'exception class');

finish('errors');
