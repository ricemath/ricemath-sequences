<?php

declare(strict_types=1);

namespace RiceMath\Sequences;

/** The kind of an error. The first six values are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case Overflow = 2;
    case NoValue = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    /** The C library was not found or not loaded. */
    case LibraryUnavailable = 100;

    /** Return the kind for a code of the C library; a code that is not known gives UnknownError. */
    public static function fromCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UnknownError;
    }

    /** Return the name in capital letters, for example OVERFLOW. */
    public function label(): string
    {
        return strtoupper((string) preg_replace('/(?<!^)[A-Z]/', '_$0', $this->name));
    }
}
