<?php

declare(strict_types=1);

namespace RiceMath\Orbit;

/** The gravity constants for the SGP4 model. */
enum Gravity: int
{
    case Wgs72 = 0;
    case Wgs84 = 1;
}
