<?php

declare(strict_types=1);

namespace RiceMath\Sequences;

use FFI;

/** Loads the C library one time. Order: RICEMATH_SEQUENCES_LIB, php/lib/, the system search. */
final class Library
{
    private static ?FFI $ffi = null;

    private function __construct()
    {
    }

    /** Return the file name of the C library for this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_sequences_capi.dll',
            'Darwin' => 'libricemath_sequences_capi.dylib',
            default => 'libricemath_sequences_capi.so',
        };
    }

    /**
     * Return the places to try, in order.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $places = [];
        $env = getenv('RICEMATH_SEQUENCES_LIB');
        if (is_string($env) && $env !== '') {
            $places[] = $env;
        }
        $places[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $places[] = self::fileName();
        return $places;
    }

    /** Return the FFI object. The first call loads the library. */
    public static function ffi(): FFI
    {
        return self::$ffi ??= self::open(self::candidates());
    }

    /**
     * Load the library from the first place that works.
     *
     * @param list<string> $places the files or names to try, in order
     */
    public static function open(array $places): FFI
    {
        if (!extension_loaded('ffi')) {
            throw new SequencesException(
                ErrorKind::LibraryUnavailable,
                0,
                'ffi',
                'the PHP extension ffi is not loaded; also set ffi.enable to 1 or preload'
            );
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $errors = [];
        foreach ($places as $place) {
            if (str_contains($place, '/') && !is_file($place)) {
                $errors[] = $place . ' (no such file)';
                continue;
            }
            try {
                return FFI::cdef($declarations, $place);
            } catch (\FFI\Exception $e) {
                $errors[] = $place . ' (' . $e->getMessage() . ')';
            }
        }
        throw new SequencesException(
            ErrorKind::LibraryUnavailable,
            0,
            'RICEMATH_SEQUENCES_LIB',
            'the C library was not found; tried: ' . implode('; ', $errors)
        );
    }
}
