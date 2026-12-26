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

// Given the C headers, when the table of the page is read, then each function has a line.
$table = explode('<!-- php-table:end -->', explode('<!-- php-table:begin -->', $page)[1] ?? '')[0];
$names = headerFunctions();
check(count($names) > 0, 'the headers have no function');
foreach ($names as $c) {
    $method = camelName(baseName($c));
    check(str_contains($table, "| `$method` |"), "the table of the page has no line for $method ($c)");
}
echo "page ok: " . count($names) . " functions in the table check\n";
