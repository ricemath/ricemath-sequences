<?php

declare(strict_types=1);

namespace RiceMath\Sequences;

/** A fraction in lowest terms. Both parts are decimal text, because they can be 128-bit numbers. */
final readonly class Fraction
{
    public function __construct(public string $numerator, public string $denominator)
    {
    }

    /** Return the text numerator/denominator. */
    public function __toString(): string
    {
        return $this->numerator . '/' . $this->denominator;
    }
}
