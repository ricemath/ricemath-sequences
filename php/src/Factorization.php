<?php

declare(strict_types=1);

namespace RiceMath\Sequences;

/** The result of a bounded factorization of a 128-bit number. */
final readonly class Factorization
{
    /**
     * @param list<Factor> $factors the primes found, in ascending order
     * @param string $rest the part that is not split, as decimal text; "1" when the work is complete
     */
    public function __construct(public array $factors, public string $rest)
    {
    }
}
