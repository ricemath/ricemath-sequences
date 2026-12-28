<?php

declare(strict_types=1);

// The small test kit of the plain test programs: each program ends with finish().

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    throw new ErrorException($text, 0, $no, $file, $line);
});

require_once dirname(__DIR__) . '/src/autoload.php';

/** @var int $checkFailures */
$checkFailures = 0;
/** @var int $checkCount */
$checkCount = 0;

/** Count one check; print a failure line when the condition is false. */
function check(bool $condition, string $what): void
{
    global $checkFailures, $checkCount;
    $checkCount++;
    if (!$condition) {
        $checkFailures++;
        if ($checkFailures <= 20) {
            fwrite(STDERR, "FAIL: $what\n");
        }
    }
}

/** Check that two values are identical. */
function checkSame(mixed $want, mixed $got, string $what): void
{
    check($want === $got, $what . ' want ' . var_export($want, true) . ' got ' . var_export($got, true));
}

/** Check that a call throws a SequencesException of the given kind; return the exception. */
function checkThrows(callable $call, RiceMath\Sequences\ErrorKind $kind, string $what): ?RiceMath\Sequences\SequencesException
{
    try {
        $call();
    } catch (RiceMath\Sequences\SequencesException $e) {
        checkSame($kind, $e->kind, $what . ' kind');
        return $e;
    }
    check(false, $what . ': no exception');
    return null;
}

/** Print the result and end the program with exit code 1 when a check failed. */
function finish(string $name): never
{
    global $checkFailures, $checkCount;
    if ($checkFailures > 0) {
        echo "$name: $checkFailures of $checkCount checks FAILED\n";
        exit(1);
    }
    echo "$name: $checkCount checks passed\n";
    exit(0);
}
