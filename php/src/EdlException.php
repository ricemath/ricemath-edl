<?php
declare(strict_types=1);
namespace RiceMath\Edl;

final class EdlException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $argument = '',
        public readonly string $reason = '',
        public readonly int $line = 0,
        public readonly int $start = 0,
        public readonly int $end = 0,
        public readonly ?int $badIndex = null,
    ) {
        parent::__construct($kind->name . ': ' . $argument . ': ' . $reason, $kind->value);
    }
}
