<?php

declare(strict_types=1);

namespace RiceMath\Orbit;

/** The direction of a transfer around the central body. */
enum Direction: int
{
    case Prograde = 0;
    case Retrograde = 1;
}
