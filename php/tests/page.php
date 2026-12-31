<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(root('php/README.md'));
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');

// Given the example of the page, when it runs, then its output is the output of the page.
check(preg_match('/```php\n(.*?)```\n/s', $page, $code) === 1, 'no php example on the page');
check(preg_match('/\nOutput:\n\n```text\n(.*?)```/s', $page, $want) === 1, 'no output block on the page');
$line = "require __DIR__ . '/vendor/autoload.php';";
check(str_contains($code[1], $line), 'the example must load vendor/autoload.php');
$dir = root('target/php');
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
$file = $dir . '/page-example.php';
file_put_contents($file, str_replace($line, "require '" . root('php/src/autoload.php') . "';", $code[1]));
$cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($file) . ' 2>&1';
exec($cmd, $lines, $status);
check($status === 0, "the example ended with status $status: " . implode("\n", $lines));
check(trim(implode("\n", $lines)) === trim($want[1]), "the output differs:\n" . implode("\n", $lines));

/**
 * Return the supported functions with no line in the page table.
 *
 * @param list<string> $names
 * @param list<string> $omitted
 * @return list<string>
 */
function missingPageFunctions(array $names, string $table, array $omitted): array
{
    $missing = [];
    foreach ($names as $c) {
        if (in_array($c, $omitted, true)) {
            continue;
        }
        $method = camelName(formBase($c));
        if (!str_contains($table, "| `$method` |")) {
            $missing[] = $c;
        }
    }
    return $missing;
}

// Given the C headers, when the page is checked, then each function has a line or an omission reason.
$table = explode('<!-- php-table:end -->', explode('<!-- php-table:begin -->', $page)[1] ?? '')[0];
$names = headerFunctions();
check(count($names) > 0, 'the headers have no function');
$omitted = [];
foreach (file(root('php/not-in-this-package.tsv'), FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    if ($line[0] === '#') {
        continue;
    }
    $cols = explode("\t", $line);
    check(count($cols) === 2 && $cols[1] !== '', 'an omitted function needs a name and a reason');
    check(in_array($cols[0], $names, true), "omission names an unknown C function: {$cols[0]}");
    $omitted[] = $cols[0];
}

// Given a missing page line, when no reason is listed, then even a number form fails.
check(missingPageFunctions(['rm_orbit_probe', 'rm_orbit_probe_ratio', 'rm_orbit_probe_i64'], '', [])
    === ['rm_orbit_probe', 'rm_orbit_probe_ratio', 'rm_orbit_probe_i64'], 'unlisted page omissions must fail');
check(missingPageFunctions(['rm_orbit_probe_ratio'], '', ['rm_orbit_probe_ratio']) === [],
    'a listed omission must not require a wrapper page line');
check(missingPageFunctions(['rm_orbit_probe'], '| `probe` |', []) === [],
    'a documented function must pass');
$missing = missingPageFunctions($names, $table, $omitted);
check($missing === [], 'the table of the page has no line or omission reason for: ' . implode(', ', $missing));
printf("page ok: %d functions checked, %d with omission reasons\n", count($names), count($omitted));
