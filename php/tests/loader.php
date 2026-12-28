<?php

declare(strict_types=1);

// Loader: the order of the places, and the exception that names what was tried.

require __DIR__ . '/check.php';

use RiceMath\Sequences\ErrorKind;
use RiceMath\Sequences\Library;

$saved = getenv('RICEMATH_SEQUENCES_LIB');

putenv('RICEMATH_SEQUENCES_LIB=/nonexistent/place/lib.so');
$places = Library::candidates();
checkSame(3, count($places), 'three places');
checkSame('/nonexistent/place/lib.so', $places[0], 'the environment variable is first');
check(str_ends_with($places[1], '/php/lib/' . Library::fileName()), 'php/lib is second');
checkSame(Library::fileName(), $places[2], 'the system search is last');

putenv('RICEMATH_SEQUENCES_LIB');
checkSame(2, count(Library::candidates()), 'with no variable there are two places');

$e = checkThrows(
    static fn () => Library::open(['/nonexistent/place/lib.so', '/nonexistent/other/lib.so']),
    ErrorKind::LibraryUnavailable,
    'no library'
);
check($e !== null && str_contains($e->getMessage(), '/nonexistent/place/lib.so'), 'the message names the first place');
check($e !== null && str_contains($e->getMessage(), '/nonexistent/other/lib.so'), 'the message names the second place');

// The library that the gate built loads from the place of the environment variable.
if (is_string($saved) && $saved !== '') {
    putenv('RICEMATH_SEQUENCES_LIB=' . $saved);
    $ffi = Library::open(Library::candidates());
    check((string) $ffi->rm_sequences_version() !== '', 'the library loads from the environment variable');
    // A bad variable does not stop the next place; the error names it when none works.
    putenv('RICEMATH_SEQUENCES_LIB=/nonexistent/place/lib.so');
    $names = Library::candidates();
    check($names[0] === '/nonexistent/place/lib.so', 'bad variable listed first');
    putenv('RICEMATH_SEQUENCES_LIB=' . $saved);
} else {
    echo "loader: RICEMATH_SEQUENCES_LIB is not set, the load of the built library was not tested\n";
}

finish('loader');
