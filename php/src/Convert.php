<?php

declare(strict_types=1);

namespace RiceMath\Sequences;

use FFI;
use FFI\CData;

/** Number conversion between PHP values and the C types. Internal. */
final class Convert
{
    private const MASK = 0xFFFFFFFF;

    private function __construct()
    {
    }

    /** Return a u64 value as an int, or as decimal text when it is above PHP_INT_MAX. */
    public static function fromU64(int $v): int|string
    {
        return $v >= 0 ? $v : sprintf('%u', $v);
    }

    /** Check a u64 argument and return its bit pattern as a PHP int. */
    public static function u64(int|string $v, string $field = 'value'): int
    {
        if (is_int($v)) {
            if ($v < 0) {
                throw SequencesException::invalid($field, 'the number must not be negative');
            }
            return $v;
        }
        [$lo, $hi] = self::limbs($v, false, $field);
        if ($hi !== 0) {
            throw SequencesException::invalid($field, 'the number does not fit 64 bits');
        }
        return $lo;
    }

    /** Check a u32 argument. */
    public static function u32(int|string $v, string $field = 'value'): int
    {
        $n = self::u64($v, $field);
        if ($n < 0 || $n > self::MASK) {
            throw SequencesException::invalid($field, 'the number does not fit 32 bits');
        }
        return $n;
    }

    /** Check a length or a count argument. */
    public static function length(int $v, string $field): int
    {
        if ($v < 0 || $v > 0x7FFFFFFF) {
            throw SequencesException::invalid($field, 'the length is out of range');
        }
        return $v;
    }

    /**
     * Parse decimal text into the low and the high 64 bits of a 128-bit number.
     *
     * @return array{int, int}
     */
    public static function limbs(int|string $v, bool $signed, string $field): array
    {
        $text = (string) $v;
        if (preg_match('/^(-?)(0|[1-9][0-9]*)$/', $text, $m) !== 1) {
            throw SequencesException::invalid($field, 'the value is not a whole number');
        }
        $negative = $m[1] === '-';
        if ($negative && !$signed) {
            throw SequencesException::invalid($field, 'the number must not be negative');
        }
        $limb = [0, 0, 0, 0];
        foreach (str_split($m[2]) as $digit) {
            $carry = (int) $digit;
            for ($i = 0; $i < 4; $i++) {
                $t = $limb[$i] * 10 + $carry;
                $limb[$i] = $t & self::MASK;
                $carry = $t >> 32;
            }
            if ($carry !== 0) {
                throw SequencesException::invalid($field, 'the number does not fit 128 bits');
            }
        }
        $top = $limb[3] >> 31;
        $zero = $limb === [0, 0, 0, 0];
        if ($signed && $top === 1 && !($negative && $limb === [0, 0, 0, 0x80000000])) {
            throw SequencesException::invalid($field, 'the number does not fit 128 bits');
        }
        if ($negative && !$zero) {
            $limb = self::negate($limb);
        }
        return [($limb[1] << 32) | $limb[0], ($limb[3] << 32) | $limb[2]];
    }

    /**
     * Return the two's complement of four 32-bit limbs.
     *
     * @param array<int, int> $limb
     * @return array<int, int>
     */
    private static function negate(array $limb): array
    {
        $carry = 1;
        for ($i = 0; $i < 4; $i++) {
            $t = (~$limb[$i] & self::MASK) + $carry;
            $limb[$i] = $t & self::MASK;
            $carry = $t >> 32;
        }
        return $limb;
    }

    /** Return decimal text of a 128-bit number from its low and high 64 bits. */
    public static function decimal(int $lo, int $hi, bool $signed): string
    {
        $limb = [$lo & self::MASK, ($lo >> 32) & self::MASK, $hi & self::MASK, ($hi >> 32) & self::MASK];
        $negative = $signed && ($limb[3] >> 31) === 1;
        if ($negative) {
            $limb = self::negate($limb);
        }
        $chunks = [];
        while ($limb !== [0, 0, 0, 0]) {
            $rest = 0;
            for ($i = 3; $i >= 0; $i--) {
                $cur = ($rest << 32) | $limb[$i];
                $limb[$i] = intdiv($cur, 1000000000);
                $rest = $cur % 1000000000;
            }
            $chunks[] = $rest;
        }
        if ($chunks === []) {
            return '0';
        }
        $text = (string) array_pop($chunks);
        while ($chunks !== []) {
            $text .= str_pad((string) array_pop($chunks), 9, '0', STR_PAD_LEFT);
        }
        return ($negative ? '-' : '') . $text;
    }

    /** Read element i of an array of 128-bit numbers as decimal text. */
    public static function read128(CData $array, int $i, bool $signed): string
    {
        return self::decimal($array[$i]->lo, $array[$i]->hi, $signed);
    }

    /**
     * Make an owned array of 128-bit numbers from a list of int or text values.
     *
     * @param array<int, int|string> $values
     */
    public static function array128(FFI $ffi, array $values, bool $signed, string $field): CData
    {
        $buffer = self::buffer128($ffi, count($values), $signed);
        foreach (array_values($values) as $i => $v) {
            [$lo, $hi] = self::limbs($v, $signed, $field);
            $buffer[$i]->lo = $lo;
            $buffer[$i]->hi = $hi;
        }
        return $buffer;
    }

    /** Make a zeroed array of 128-bit numbers. It uses the C allocator, so it has 16-byte alignment. */
    public static function buffer128(FFI $ffi, int $length, bool $signed): CData
    {
        $type = $signed ? 'rm_sequences_i128' : 'rm_sequences_u128';
        return $ffi->new($type . '[' . max(1, $length) . ']', true, true);
    }

    /**
     * Make an owned array of u64 numbers from a list of int or text values.
     *
     * @param array<int, int|string> $values
     */
    public static function array64(FFI $ffi, array $values, string $field): CData
    {
        $buffer = $ffi->new('uint64_t[' . max(1, count($values)) . ']', true, true);
        foreach (array_values($values) as $i => $v) {
            $buffer[$i] = self::u64($v, $field);
        }
        return $buffer;
    }

    /** Make a 128-bit number that is passed by value. */
    public static function value128(FFI $ffi, int|string $v, string $field): CData
    {
        [$lo, $hi] = self::limbs($v, false, $field);
        $struct = $ffi->new('rm_sequences_u128');
        $struct->lo = $lo;
        $struct->hi = $hi;
        return $struct;
    }
}
