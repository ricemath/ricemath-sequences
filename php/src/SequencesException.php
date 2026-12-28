<?php

declare(strict_types=1);

namespace RiceMath\Sequences;

use FFI;
use FFI\CData;

/** The one exception of the package. It has the fields of the error detail of the C library. */
final class SequencesException extends \RuntimeException
{
    public const SET_EXPECTED = 1;
    public const SET_FOUND = 2;
    public const SET_INDEX = 4;
    public const SET_EXPECTED_VALUE = 8;
    public const SET_FOUND_VALUE = 16;

    /**
     * @param int|string|null $expected a count that the library expected, or null
     * @param int|string|null $found a count that the library found, or null
     * @param int|string|null $index an index, or null
     */
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $position = 0,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int|string|null $expected = null,
        public readonly int|string|null $found = null,
        public readonly int|string|null $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $text = $kind->label() . ': ' . $reason;
        if ($field !== '') {
            $text .= ' (argument ' . $field . ($position > 0 ? ', place ' . $position : '') . ')';
        }
        parent::__construct($text, $kind->value);
    }

    /** Make an error for a bad value that the package finds before the call. */
    public static function invalid(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, 0, $field, $reason);
    }

    /** Make an error from a return code and the filled error detail of the C library. */
    public static function fromDetail(int $code, CData $detail): self
    {
        $set = $detail->set;
        return new self(
            ErrorKind::fromCode($code),
            $code >> 8,
            rtrim(FFI::string($detail->field), "\0"),
            rtrim(FFI::string($detail->reason), "\0"),
            ($set & self::SET_EXPECTED) !== 0 ? Convert::fromU64($detail->expected) : null,
            ($set & self::SET_FOUND) !== 0 ? Convert::fromU64($detail->found) : null,
            ($set & self::SET_INDEX) !== 0 ? Convert::fromU64($detail->index) : null,
            ($set & self::SET_EXPECTED_VALUE) !== 0 ? $detail->expected_value : null,
            ($set & self::SET_FOUND_VALUE) !== 0 ? $detail->found_value : null,
        );
    }
}
