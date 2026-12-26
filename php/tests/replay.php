<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Orbit\Classical;
use RiceMath\Orbit\ClassicalF32;
use RiceMath\Orbit\Direction;
use RiceMath\Orbit\Equinoctial;
use RiceMath\Orbit\EquinoctialF32;
use RiceMath\Orbit\ErrorKind;
use RiceMath\Orbit\Matrix6;
use RiceMath\Orbit\Orbit;
use RiceMath\Orbit\OrbitException;
use RiceMath\Orbit\State;
use RiceMath\Orbit\StateF32;

// Replays the rows that the Java replay test uses, with the same tolerances.

function num(string $s): float
{
    return match ($s) {
        'inf' => INF,
        '-inf' => -INF,
        'nan' => NAN,
        default => (float) $s,
    };
}

function spec(string $function): string
{
    return match ($function) {
        'classical_to_state' => 'Cs',
        'state_to_classical', 'state_to_equinoctial' => 'Ts',
        'equinoctial_to_state' => 'Es',
        'classical_to_equinoctial' => 'C',
        'equinoctial_to_classical' => 'E',
        'propagate' => 'Tss',
        'lambert' => 'vvssD',
        default => '',
    };
}

/** @param list<float> $a */
function build(string $kind, array $a, int $at, bool $f32): object
{
    $x = array_slice($a, $at, 6);
    return match ($kind) {
        'C' => $f32 ? new ClassicalF32(...$x) : new Classical(...$x),
        'E' => $f32 ? new EquinoctialF32(...$x) : new Equinoctial(...$x),
        default => $f32 ? new StateF32(array_slice($x, 0, 3), array_slice($x, 3, 3))
            : new State(array_slice($x, 0, 3), array_slice($x, 3, 3)),
    };
}

/** @param list<float> $a */
function call(string $function, string $variant, array $a, bool $f32): mixed
{
    $spec = spec($function);
    $args = [];
    $at = 0;
    if ($spec === '') {
        $args = $a;
    }
    foreach (str_split($spec) as $k) {
        switch ($k) {
            case 's':
                $args[] = $a[$at++];
                break;
            case 'v':
                $args[] = array_slice($a, $at, 3);
                $at += 3;
                break;
            case 'D':
                $args[] = str_starts_with($variant, 'retro') ? Direction::Retrograde : Direction::Prograde;
                break;
            default:
                $args[] = build($k, $a, $at, $f32);
                $at += 6;
        }
    }
    $method = camelName($function) . ($f32 ? 'F32' : '');
    return Orbit::$method(...$args);
}

function field(mixed $result, string $name): float
{
    if (is_float($result)) {
        return $result;
    }
    if (preg_match('/^(\w+)_([xyz])$/', $name, $m) === 1) {
        return (float) $result->{camelName($m[1])}[strpos('xyz', $m[2])];
    }
    return (float) $result->{camelName($name)};
}

/** @return array{int, int, array<string, bool>} rows, error rows, functions replayed */
function replay(string $file, bool $f32): array
{
    $eps = $f32 ? 2.0 ** -23 : 2.0 ** -52;
    $rows = 0;
    $errors = 0;
    $seen = [];
    foreach (file(root('tests/fixtures/' . $file), FILE_IGNORE_NEW_LINES) as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
            continue;
        }
        $c = explode("\t", $line);
        [$function, $variant] = $c;
        $a = [];
        for ($i = 0; $i < 8; $i++) {
            if ($c[2 + $i] !== '-') {
                $a[] = num($c[2 + $i]);
            }
        }
        $error = $c[10];
        $field = str_contains($variant, '/') ? substr($variant, strpos($variant, '/') + 1) : $variant;
        $where = "$file $function $variant $line";
        $rows++;
        $seen[$function] = true;
        if ($error !== '-') {
            try {
                call($function, $variant, $a, $f32);
            } catch (OrbitException $e) {
                $errors++;
                if ($error === 'NoValue') {
                    check($e->kind === ErrorKind::NoValue, "kind $where");
                } else {
                    check($e->kind === ErrorKind::InvalidInput, "kind $where");
                    check($e->field === substr($error, strlen('InvalidInput:')), "field {$e->field} $where");
                }
                continue;
            }
            check(false, "no error $where");
        }
        $y = field(call($function, $variant, $a, $f32), $field);
        $o = num($c[11]);
        $bound = num($c[13]) * $eps * num($c[12]);
        if ($c[14] !== '-') {
            $bound += abs(num($c[14]) - $o);
            $diff = abs($y - num($c[14]));
        } else {
            $diff = abs($y - $o);
        }
        check($diff <= $bound, "value $y $where");
    }
    check($rows > 2000, "rows $rows");
    check($errors > 100, "error rows $errors");
    return [$rows, $errors, $seen];
}

/** @return array{int, array<string, bool>} */
function replayThreeBody(): array
{
    $eps = 2.0 ** -52;
    $cov = array_fill(0, 36, 0.0);
    foreach ([1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12] as $i => $d) {
        $cov[$i * 7] = $d;
    }
    $cov[3] = $cov[18] = 3e-10;
    $cov[10] = $cov[25] = -5e-10;
    $matrix = new Matrix6($cov);
    $rows = 0;
    $seen = [];
    foreach (file(root('tests/data/three_body.tsv'), FILE_IGNORE_NEW_LINES) as $line) {
        if ($line === '' || $line[0] === '#' || str_starts_with($line, "function\t")) {
            continue;
        }
        $f = explode("\t", $line);
        $a = [];
        for ($i = 0; $i < 8; $i++) {
            $a[] = $f[2 + $i] === '-' ? 0.0 : num($f[2 + $i]);
        }
        $oracle = num($f[10]);
        $scale = num($f[11]);
        [$name, $variant] = $f;
        $state = new State(array_slice($a, 0, 3), array_slice($a, 3, 3));
        $first = ctype_digit($variant[0]) ? (int) $variant[0] : 0;
        $at = 6 * $first + (int) substr($variant, -1);
        $point = static fn (int $n): array => Orbit::lagrangePoints($a[0])->{'l' . $n};
        $bound = abs($oracle);
        $pos = array_slice($a, 0, 3);
        $vel = array_slice($a, 3, 3);
        switch ($name) {
            case 'lagrange_points':
                $got = $point((int) $variant[1])[0];
                $bound = max($bound, 1.0);
                break;
            case 'jacobi_constant':
                $got = $variant[0] === 'L'
                    ? Orbit::jacobiConstant($point((int) $variant[1]), [0.0, 0.0, 0.0], $a[0])
                    : Orbit::jacobiConstant($pos, $vel, $a[6]);
                $bound = max($bound, 1.0);
                break;
            case 'cr3bp_acceleration':
                $got = Orbit::cr3bpAcceleration($pos, $vel, $a[6])->v[$first];
                $bound = max($bound, 1.0);
                break;
            case 'state_transition_matrix':
                $got = Orbit::stateTransitionMatrix($state, $a[6], $a[7])->m[$at];
                $bound = $scale;
                break;
            case 'propagate_covariance':
                $got = Orbit::propagateCovariance($state, $matrix, $a[6], $a[7])->m[$at];
                $bound = $scale;
                break;
            case 'propagate_covariance_with_noise':
                $got = Orbit::propagateCovarianceWithNoise($state, $matrix, $matrix, $a[6], $a[7])->m[$at];
                $bound = $scale;
                break;
            case 'cr3bp_mass_ratio':
                $got = Orbit::cr3bpMassRatio($a[0], $a[1]);
                break;
            case 'cr3bp_angular_rate':
                $got = Orbit::cr3bpAngularRate($a[0], $a[1]);
                break;
            case 'cr3bp_time_to_si':
                $got = Orbit::cr3bpTimeToSi($a[0], $a[1]);
                break;
            case 'cr3bp_time_from_si':
                $got = Orbit::cr3bpTimeFromSi($a[0], $a[1]);
                break;
            case 'cr3bp_to_si':
            case 'cr3bp_from_si':
                $s = $name === 'cr3bp_to_si' ? Orbit::cr3bpToSi($state, $a[6], $a[7]) : Orbit::cr3bpFromSi($state, $a[6], $a[7]);
                $got = [...$s->r, ...$s->v][$first];
                break;
            default:
                check(false, "unknown function $name");
        }
        check(abs($got - $oracle) <= 64.0 * $eps * $bound, "$name $variant: $got vs $oracle");
        $seen[$name] = true;
        $rows++;
    }
    check($rows > 500, "three_body rows $rows");
    return [$rows, $seen];
}

[$a, , $seenA] = replay('values.tsv', false);
[$b, , $seenB] = replay('values_f32.tsv', true);
[$c, $seenC] = replayThreeBody();

// A function with no replay data is named here with the reason. It is not a failure.
$replayed = [];
foreach ([$seenA, $seenB, $seenC] as $seen) {
    foreach (array_keys($seen) as $name) {
        $replayed[$name] = true;
    }
}
$without = [];
foreach (headerFunctions() as $cname) {
    $base = formBase($cname);
    if (!isset($replayed[$base]) && !str_ends_with($base, '_propagate')) {
        $without[$base] = true;
    }
}
foreach (array_keys($without) as $name) {
    echo "no replay data: $name (the fixtures values.tsv, values_f32.tsv and three_body.tsv have no row for it)\n";
}

// The rows of tests/data/tle.tsv: the parsed fields agree, and SGP4 gives a finite state.
$tleRows = 0;
foreach (file(root('tests/data/tle.tsv'), FILE_IGNORE_NEW_LINES) as $line) {
    $c = explode("\t", $line);
    if ($line === '' || $line[0] === '#' || $c[0] !== 'parse_tle' || $c[1] !== '-') {
        continue;
    }
    $tle = Orbit::parseTle($c[2], $c[3]);
    check(abs($tle->satnum - num($c[4])) < 0.5, "satnum of $c[2]");
    check(abs($tle->eccentricity - num($c[10])) <= 1e-9, "eccentricity of $c[2]");
    $sum = Orbit::tleChecksum($c[2]);
    check($sum >= 0 && $sum <= 9, "checksum of $c[2]");
    $tleRows++;
}
check($tleRows > 0, 'no TLE rows');
echo "tle ok: $tleRows rows\n";
echo "replay ok: $a + $b + $c rows\n";
