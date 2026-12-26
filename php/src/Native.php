<?php

declare(strict_types=1);

namespace RiceMath\Orbit;

use FFI;
use FFI\CData;

/** Small helpers for the generated code. */
final class Native
{
    private function __construct()
    {
    }

    /**
     * Make a C array of 3 numbers.
     *
     * @param array<int, int|float> $values
     */
    public static function vector(FFI $ffi, string $type, array $values, string $name): CData
    {
        self::count($values, 3, $name);
        $c = $ffi->new($type . '[3]');
        $i = 0;
        foreach ($values as $x) {
            $c[$i++] = (float) $x;
        }
        return $c;
    }

    /**
     * Check the length of an array.
     *
     * @param array<int|string, mixed> $values
     */
    public static function count(array $values, int $n, string $name): void
    {
        if (count($values) !== $n || !array_is_list($values)) {
            throw OrbitException::invalid($name, 'a list of ' . $n . ' numbers is needed');
        }
    }

    /**
     * Read the items of a C array.
     *
     * @return list<int|float>
     */
    public static function items(CData $array, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = $array[$i];
        }
        return $out;
    }
}
