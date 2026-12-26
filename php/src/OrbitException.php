<?php

declare(strict_types=1);

namespace RiceMath\Orbit;

use FFI;
use FFI\CData;

/** The one error class of the package. */
final class OrbitException extends \RuntimeException
{
    public function __construct(
        string $message,
        public readonly ErrorKind $kind,
        public readonly int $status = 0,
        public readonly ?int $position = null,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $detailSet = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($message, $status);
    }

    /** Build an error from the status code and the error detail of a call. */
    public static function fromCall(FFI $ffi, int $status, CData $d, string $method): self
    {
        $kind = ErrorKind::fromStatus($status);
        $position = $status >= 256 ? intdiv($status, 256) - 1 : null;
        $field = self::text($d->field);
        $reason = self::text($d->reason);
        $kindName = $ffi->rm_orbit_error_kind_name($status);
        $message = $method . ': ' . $kindName . ($field !== '' ? ' (' . $field . ')' : '')
            . ($reason !== '' ? ': ' . $reason : '');
        return new self(
            $message,
            $kind,
            $status,
            $position,
            $field,
            $reason,
            $d->set,
            $d->expected,
            $d->found,
            $d->index,
            $d->expected_value,
            $d->found_value,
        );
    }

    /** Build an error for an input that the package rejects before the call. */
    public static function invalid(string $field, string $reason): self
    {
        return new self('invalid input (' . $field . '): ' . $reason, ErrorKind::InvalidInput, 1, null, $field, $reason);
    }

    private static function text(CData $chars): string
    {
        $text = '';
        for ($i = 0; $i < FFI::sizeof($chars); $i++) {
            if ($chars[$i] === "\0") {
                break;
            }
            $text .= $chars[$i];
        }
        return $text;
    }
}
