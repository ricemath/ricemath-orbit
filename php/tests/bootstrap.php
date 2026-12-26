<?php

declare(strict_types=1);

// Shared helpers of the plain test programs. A failed check ends the program with exit code 1.

error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $no, string $text, string $file, int $line): bool {
    fwrite(STDERR, "PHP message ($no): $text at $file:$line\n");
    exit(1);
});

require_once dirname(__DIR__) . '/src/autoload.php';

function root(string $path = ''): string
{
    return dirname(__DIR__, 2) . ($path === '' ? '' : '/' . $path);
}

function check(bool $ok, string $what): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: $what\n");
        exit(1);
    }
}

function camelName(string $snake): string
{
    $parts = explode('_', $snake);
    return array_shift($parts) . implode('', array_map('ucfirst', $parts));
}

/** @return list<string> the names of the C functions of both headers */
function headerFunctions(): array
{
    $names = [];
    foreach (['ricemath_orbit.h', 'ricemath_orbit_uncertain.h'] as $header) {
        $text = (string) file_get_contents(root('capi/include/' . $header));
        preg_match_all('/^(?:int32_t|const char \*) ?(rm_orbit_\w+)\(/m', $text, $m);
        array_push($names, ...$m[1]);
    }
    return array_values(array_unique($names));
}

/** The name of a function without the form suffixes, as the page lists it. */
function formBase(string $c): string
{
    $base = substr($c, strlen('rm_orbit_'));
    $base = (string) preg_replace('/_u$/', '', $base);
    return (string) preg_replace('/_f32$/', '', $base);
}
