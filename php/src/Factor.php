<?php

declare(strict_types=1);

namespace RiceMath\Sequences;

/** A prime and its exponent in a factorization. The prime is an int, or decimal text above PHP_INT_MAX. */
final readonly class Factor
{
    public function __construct(public int|string $prime, public int $exponent)
    {
    }
}
