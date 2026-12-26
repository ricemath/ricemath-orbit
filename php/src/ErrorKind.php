<?php

declare(strict_types=1);

namespace RiceMath\Orbit;

/** The kind of an error. The numbers are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NoConvergence = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    /** The C library was not found or not loaded. */
    case Library = 100;

    /** Return the kind of a status code of the C library. */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status % 256) ?? self::UnknownError;
    }
}
