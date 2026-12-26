<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Orbit\ErrorKind;
use RiceMath\Orbit\Library;
use RiceMath\Orbit\OrbitException;

// Given no library at the named places, when the loader runs, then the error names each place.
try {
    Library::load('/no/such/place/' . Library::fileName(), '/no/such/folder');
    check(false, 'the loader found a library that is not there');
} catch (OrbitException $e) {
    check($e->kind === ErrorKind::Library, 'kind of the loader error');
    check(str_contains($e->getMessage(), '/no/such/place/'), 'message names RICEMATH_ORBIT_LIB');
    check(str_contains($e->getMessage(), '/no/such/folder'), 'message names the folder');
    check(str_contains($e->getMessage(), 'system search'), 'message names the system search');
}

// Given a good path in the first place, when the loader runs, then it loads the library.
$env = getenv('RICEMATH_ORBIT_LIB');
check($env !== false && $env !== '', 'RICEMATH_ORBIT_LIB must name the built library for this test');
$ffi = Library::load((string) $env, '/no/such/folder');
check($ffi->rm_orbit_version() !== '', 'version through the loaded library');

// Given a bad first place and a good folder, when the loader runs, then the folder is used.
$ffi = Library::load('/no/such/place', dirname((string) $env));
check($ffi->rm_orbit_version() !== '', 'folder place');
echo "loader ok\n";
