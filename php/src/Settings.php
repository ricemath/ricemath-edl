<?php
declare(strict_types=1);
namespace RiceMath\Edl;

/** Own the aligned memory of one independent settings block. */
final class Settings
{
    public readonly \FFI\CData $pointer;
    private readonly \FFI\CData $storage;

    public function __construct()
    {
        $ffi = Native::ffi();
        $size = $ffi->rm_edl_settings_size();
        $align = $ffi->rm_edl_settings_align();
        // An array of alignment-sized primitive cells has the required alignment.
        $cell = match ($align) { 1 => 'uint8_t', 2 => 'uint16_t', 4 => 'uint32_t', 8 => 'uint64_t',
            default => throw new EdlException(ErrorKind::BAD_ARGUMENT, 'alignment', 'unsupported alignment') };
        $this->storage = $ffi->new($cell . '[' . (int) ceil($size / $align) . ']');
        $this->pointer = $ffi->cast('rm_edl_settings *', \FFI::addr($this->storage[0]));
        $detail = $ffi->new('rm_edl_detail_t');
        $status = $ffi->rm_edl_settings_default($this->pointer, \FFI::addr($detail));
        if ($status !== 0) {
            throw new EdlException(ErrorKind::from($status), 'settings', 'initialization failed');
        }
    }
}
