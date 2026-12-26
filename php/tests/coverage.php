<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

/**
 * Return the functions that have no call in the wrapper and no line in the list.
 *
 * @param list<string> $names
 * @param array<string, string> $listed
 * @return list<string>
 */
function missingFunctions(array $names, string $source, array $listed): array
{
    $missing = [];
    foreach ($names as $name) {
        if (!str_contains($source, '$ffi->' . $name . '(') && !str_contains($source, 'Library::ffi()->' . $name . '(')
            && !isset($listed[$name])) {
            $missing[] = $name;
        }
    }
    return $missing;
}

$names = headerFunctions();
check(count($names) > 0, 'the headers have no function');
$source = (string) file_get_contents(root('php/src/Orbit.php'));
$listed = [];
foreach (file(root('php/not-in-this-package.tsv'), FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    if ($line[0] === '#') {
        continue;
    }
    $cols = explode("\t", $line);
    check(count($cols) === 2 && $cols[1] !== '', 'a line of not-in-this-package.tsv needs a function and a reason: ' . $line);
    $listed[$cols[0]] = $cols[1];
}
foreach (array_keys($listed) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names $name, which is not in the headers");
}

// Given a function with no call and no line, when the check runs, then it names the function.
$probe = missingFunctions([...$names, 'rm_orbit_no_such_function'], $source, $listed);
check($probe === ['rm_orbit_no_such_function'], 'the check does not name a missing function');

$missing = missingFunctions($names, $source, $listed);
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
printf("coverage ok: %d functions, %d in the list of functions that are not in this package\n", count($names), count($listed));
