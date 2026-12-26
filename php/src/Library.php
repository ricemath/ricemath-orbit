<?php

declare(strict_types=1);

namespace RiceMath\Orbit;

use FFI;

/** Loads the C library once. */
final class Library
{
    private static ?FFI $ffi = null;

    private function __construct()
    {
    }

    /** Return the FFI object of the C library. */
    public static function ffi(): FFI
    {
        if (self::$ffi === null) {
            $env = getenv('RICEMATH_ORBIT_LIB');
            self::$ffi = self::load($env === false ? '' : $env, dirname(__DIR__) . '/lib');
        }
        return self::$ffi;
    }

    /** Return the file name of the library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => 'ricemath_orbit_capi.dll',
            'Darwin' => 'libricemath_orbit_capi.dylib',
            default => 'libricemath_orbit_capi.so',
        };
    }

    /**
     * Load the library: first the path in the argument $env, then the folder $dir, then the system.
     *
     * @throws OrbitException when no place has the library; the text names each place
     */
    public static function load(string $env, string $dir): FFI
    {
        if (!extension_loaded('ffi')) {
            throw new OrbitException('the PHP extension ffi is not loaded', ErrorKind::Library);
        }
        $code = file_get_contents(__DIR__ . '/declarations.h');
        $places = [];
        if ($env !== '') {
            $places[] = ['RICEMATH_ORBIT_LIB', $env];
        }
        $places[] = ['folder php/lib', $dir . '/' . self::fileName()];
        $places[] = ['system search', self::fileName()];
        $tried = [];
        foreach ($places as [$label, $path]) {
            try {
                return FFI::cdef((string) $code, $path);
            } catch (\Throwable $e) {
                $tried[] = $label . ' (' . $path . '): ' . $e->getMessage();
            }
        }
        throw new OrbitException(
            'the C library of ricemath-orbit was not loaded. Tried: ' . implode('; ', $tried),
            ErrorKind::Library,
        );
    }
}
