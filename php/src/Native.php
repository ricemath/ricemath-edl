<?php
declare(strict_types=1);
namespace RiceMath\Edl;

/** Internal FFI loader and checked buffer conversion. */
final class Native
{
    private static ?\FFI $ffi = null;

    public static function candidates(): array
    {
        $names = match (PHP_OS_FAMILY) {
            'Windows' => ['ricemath_edl_capi.dll'],
            'Darwin' => ['libricemath_edl_capi.dylib'],
            default => ['libricemath_edl_capi.so'],
        };
        $paths = [];
        $env = getenv('RICEMATH_EDL_LIB');
        if ($env !== false && $env !== '') {
            $paths[] = $env;
        }
        foreach ($names as $name) {
            $paths[] = dirname(__DIR__) . '/lib/' . $name;
        }
        return [...$paths, ...$names];
    }

    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        $tried = [];
        $header = file_get_contents(__DIR__ . '/declarations.h');
        foreach (self::candidates() as $path) {
            try {
                self::$ffi = \FFI::cdef($header, $path);
                return self::$ffi;
            } catch (\Throwable $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw new EdlException(ErrorKind::LOADER, 'library', 'Tried: ' . implode('; ', $tried));
    }

    private static function text(?\FFI\CData $pointer, int $length): string
    {
        return $length === 0 ? '' : \FFI::string(self::ffi()->cast('char *', $pointer), $length);
    }

    private static function buffer(string $kind, array|string $values): \FFI\CData
    {
        $size = is_string($values) ? strlen($values) : count($values);
        $buffer = self::ffi()->new($kind . '[' . max(1, $size) . ']');
        if (is_string($values)) {
            if ($size > 0) {
                \FFI::memcpy($buffer, $values, $size);
            }
        } else {
            foreach (array_values($values) as $index => $value) {
                if (is_object($value)) {
                    foreach (get_object_vars($value) as $field => $item) {
                        $buffer[$index]->$field = $item;
                    }
                } else {
                    $buffer[$index] = $value;
                }
            }
        }
        return $buffer;
    }

    private static function record(\FFI\CData $value, string $kind): object
    {
        $class = __NAMESPACE__ . '\\' . str_replace(' ', '', ucwords(
            substr($kind, strlen('rm_edl_'), -2), '_'));
        $fields = [];
        foreach (self::ffi()->type($kind)->getStructFieldNames() as $field) {
            if (str_ends_with($field, '_len')) {
                continue;
            }
            $item = $value->$field;
            $fields[] = array_key_exists($field . '_len', array_fill_keys(
                self::ffi()->type($kind)->getStructFieldNames(), true))
                ? self::text($item, $value->{$field . '_len'}) : $item;
        }
        return new $class(...$fields);
    }

    private static function checkStatus(int $status, \FFI\CData $detail, ?int $bad): void
    {
        if ($status !== 0) {
            throw new EdlException(ErrorKind::from($status),
                self::text($detail->argument, $detail->argument_len),
                self::text($detail->reason, $detail->reason_len),
                $detail->line, $detail->start, $detail->end, $bad);
        }
    }

    private static function validate(array $meta, array $inputs): int
    {
        $length = null;
        foreach ($meta['params'] as [$kind, $name]) {
            if (!isset($inputs[$name]) || !is_array($inputs[$name])) {
                continue;
            }
            $n = count($inputs[$name]);
            $expected = match ($name) {
                'inputs', 'values', 'std_devs' => $meta['nin'],
                'correlation' => $meta['nin'] * $meta['nin'],
                'covariance_m2' => 4,
                default => null,
            };
            if ($expected !== null && $n !== $expected) {
                throw new EdlException(ErrorKind::LENGTH_MISMATCH, $name, "expected $expected elements");
            }
            if ($expected === null) {
                $length ??= $n;
                if ($n !== $length) {
                    throw new EdlException(ErrorKind::LENGTH_MISMATCH, $name, 'input lengths differ');
                }
            }
            if ($name === 'inputs') {
                foreach ($inputs[$name] as $item) {
                    if (!$item instanceof Measured) {
                        throw new EdlException(ErrorKind::BAD_ARGUMENT, $name, 'use Measured values');
                    }
                }
            }
        }
        return $length ?? 0;
    }

    public static function call(string $symbol, string $description, array $inputs): mixed
    {
        $meta = json_decode($description, true, flags: JSON_THROW_ON_ERROR);
        $length = self::validate($meta, $inputs);
        $ffi = self::ffi();
        $detail = $ffi->new('rm_edl_detail_t');
        $args = $keep = $outputs = [];
        foreach ($meta['params'] as [$kind, $name]) {
            if ($name === 'detail') {
                $args[] = \FFI::addr($detail);
            } elseif (in_array($name, ['len', 'count', 'out_len'], true)) {
                $args[] = $length;
            } elseif ($name === 'cap') {
                $args[] = 0;
            } elseif ($name === 'key_lens') {
                $keep[$name] = self::buffer('size_t', array_map('strlen', $inputs['keys']));
                $args[] = $keep[$name];
            } elseif (str_ends_with($name, '_len')) {
                $key = substr($name, 0, -4);
                $args[] = strlen($inputs[$key] ?? $inputs[$key . '_ptr']);
            } elseif (isset($inputs[$name])) {
                $value = $inputs[$name];
                if ($value instanceof Settings) {
                    $args[] = $value->pointer;
                } elseif ($value instanceof DeploymentLimits) {
                    $keep[$name] = self::buffer('rm_edl_deployment_limits_t', [$value]);
                    $args[] = $keep[$name];
                } elseif ($name === 'keys') {
                    $keys = $ffi->new('const uint8_t *[' . max(1, count($value)) . ']');
                    foreach (array_values($value) as $i => $key) {
                        $keep['key' . $i] = self::buffer('uint8_t', $key);
                        $keys[$i] = $keep['key' . $i];
                    }
                    $keep[$name] = $keys;
                    $args[] = $keys;
                } elseif (is_string($value) || is_array($value)) {
                    $base = trim(str_replace(['const', '*'], '', $kind));
                    $keep[$name] = self::buffer($base, $value);
                    $args[] = $keep[$name];
                } else {
                    $args[] = $value;
                }
            } elseif ($name === 'out' && $kind === 'rm_edl_settings *') {
                $keep[$name] = new Settings();
                $outputs[$name] = $keep[$name];
                $args[] = $keep[$name]->pointer;
            } else {
                $base = trim(str_replace('*', '', $kind));
                $size = match ($name) {
                    'gradient' => $meta['nin'] * (str_contains($symbol, 'refractive_index') ? 2 : 1),
                    'buf' => 1,
                    'out' => str_ends_with($symbol, '_batch') ? $length
                        : (str_contains($symbol, 'refractive_index') ? 2 : 1),
                    default => 1,
                };
                $buffer = $ffi->new($base . '[' . max(1, $size) . ']');
                $keep[$name] = $buffer;
                $outputs[$name] = [$buffer, $base, $size];
                $args[] = $buffer;
            }
        }
        $status = $ffi->$symbol(...$args);
        if ($meta['ret'] === 'size_t') {
            return $status;
        }
        self::checkStatus($status, $detail,
            isset($keep['bad_index']) ? $keep['bad_index'][0] : null);
        if (isset($outputs['buf'])) {
            $needed = $keep['needed'][0];
            $buf = $ffi->new('uint8_t[' . max(1, $needed) . ']');
            // The first call asked for the required byte count. Retry with that capacity.
            foreach ($meta['params'] as $i => [$kind, $name]) {
                if ($name === 'buf') { $args[$i] = $buf; }
                if ($name === 'cap') { $args[$i] = $needed; }
            }
            self::checkStatus($ffi->$symbol(...$args), $detail, null);
            return self::text(\FFI::addr($buf[0]), $needed);
        }
        $result = [];
        foreach ($outputs as $name => $entry) {
            if (in_array($name, ['bad_index', 'needed'], true)) {
                continue;
            }
            if ($entry instanceof Settings) {
                return $entry;
            }
            [$buffer, $base, $size] = $entry;
            $values = [];
            for ($i = 0; $i < $size; $i++) {
                $values[] = str_starts_with($base, 'rm_edl_')
                    ? self::record($buffer[$i], $base) : $buffer[$i];
            }
            if ($base === 'uint64_t') {
                $result[$name] = bin2hex(strrev(\FFI::string($ffi->cast('char *', \FFI::addr($buffer[0])), 8)));
            } else {
                $result[$name] = $size === 1 && $name !== 'gradient'
                    && !str_ends_with($symbol, '_batch') ? $values[0] : $values;
            }
        }
        return count($result) === 0 ? null
            : (count($result) === 1 ? reset($result) : new Result($result));
    }
}
