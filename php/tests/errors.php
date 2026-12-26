<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Orbit\ErrorKind;
use RiceMath\Orbit\Measured;
use RiceMath\Orbit\Orbit;
use RiceMath\Orbit\OrbitException;

function expectError(callable $call, ErrorKind $kind, string $field, string $what): OrbitException
{
    try {
        $call();
    } catch (OrbitException $e) {
        check($e->kind === $kind, "$what: kind {$e->kind->name}");
        check($e->field === $field, "$what: field '{$e->field}'");
        return $e;
    }
    check(false, "$what: no OrbitException");
    throw new LogicException('unreachable');
}

$e = expectError(static fn () => Orbit::trueFromEccentric(1.0, 1.5), ErrorKind::InvalidInput, 'e', 'eccentricity');
check($e->position === 1, 'position of the input e');
check($e->status === 1 + 256 * 2, 'status code');
check(str_contains($e->getMessage(), 'trueFromEccentric'), 'message names the method');
expectError(static fn () => Orbit::trueFromEccentricF32(1.0, 1.5), ErrorKind::InvalidInput, 'e', 'eccentricity f32');
expectError(static fn () => Orbit::norm([1.0, 2.0]), ErrorKind::InvalidInput, 'a', 'short vector');
expectError(static fn () => Orbit::dot([1.0, 2.0, 3.0], [1.0, 2.0, 3.0, 4.0]), ErrorKind::InvalidInput, 'b', 'long vector');
expectError(static fn () => Orbit::trueFromEccentricU(new Measured(1.0, -1.0), new Measured(0.5, 0.0)), ErrorKind::InvalidInput, 'std_dev', 'negative standard deviation');

check(Orbit::errorKind(1 + 256) === 1, 'errorKind');
check(Orbit::errorKindName(2) !== '', 'errorKindName');
check(Orbit::version() !== '', 'version');
check(Orbit::noteText(1) !== '', 'noteText');
check(ErrorKind::fromStatus(2 + 256) === ErrorKind::NoValue, 'ErrorKind::fromStatus');

$m = Orbit::trueFromEccentricU(new Measured(1.0, 0.01), new Measured(0.5, 0.0));
check($m->stdDev > 0.0 && $m->note === 0, 'standard deviation and note');
$exact = Orbit::trueFromEccentricU(new Measured(1.0, 0.0), new Measured(0.5, 0.0));
check($exact->value === Orbit::trueFromEccentric(1.0, 0.5) && $exact->stdDev === 0.0, 'exact input gives the plain value');
echo "errors ok\n";
