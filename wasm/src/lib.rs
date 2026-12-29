//! WebAssembly build of `ricemath-edl` for `wasm32-unknown-unknown`, with named exports and no
//! `wasm-bindgen`.
//!
//! The exports are the functions of the C interface (`ricemath-edl-capi`): the plain, `_with`,
//! `_u` and `_budget` calls, the batch calls and the settings calls. A pointer is an offset in the
//! linear memory of the module and `usize` is 32 bits. Config text goes in with
//! `rm_edl_settings_apply_yaml` or `rm_edl_settings_apply_env_text`; written text comes out with
//! `rm_edl_settings_yaml`.
//!
//! Memory of the caller: `rm_edl_wasm_alloc` gives a block and `rm_edl_wasm_free` takes it back.
//! A wrong pointer or length gives a status and never a trap.

use core::alloc::Layout;
use std::alloc::{alloc_zeroed, dealloc};
use std::sync::Mutex;

pub use ricemath_edl_capi::*;

/// Status: the pointer or the length of `rm_edl_wasm_free` is not that of a block.
pub const RM_EDL_WASM_BAD_BLOCK: i32 = RM_EDL_BAD_ARGUMENT;

/// Alignment of each block; it is at least `rm_edl_settings_align()`.
pub const BLOCK_ALIGN: usize = 16;
/// The largest block in bytes.
pub const BLOCK_MAX: usize = 1 << 30;

/// The blocks in use: address and length.
static BLOCKS: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());

fn blocks() -> std::sync::MutexGuard<'static, Vec<(usize, usize)>> {
    BLOCKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Gives a zeroed block of `len` bytes, aligned to `BLOCK_ALIGN`. The result is 0 when `len` is 0
/// or more than `BLOCK_MAX`, or when there is no memory.
#[unsafe(no_mangle)]
pub extern "C" fn rm_edl_wasm_alloc(len: usize) -> *mut u8 {
    if len == 0 || len > BLOCK_MAX {
        return core::ptr::null_mut();
    }
    let Ok(layout) = Layout::from_size_align(len, BLOCK_ALIGN) else {
        return core::ptr::null_mut();
    };
    // SAFETY: the layout has a non-zero size.
    let p = unsafe { alloc_zeroed(layout) };
    if !p.is_null() {
        blocks().push((p as usize, len));
    }
    p
}

/// Takes a block back. The pointer and the length must be those of `rm_edl_wasm_alloc`; else the
/// status is `RM_EDL_WASM_BAD_BLOCK` and nothing changes.
#[unsafe(no_mangle)]
// The pointer is freed only when it is the address of a recorded block, so a wrong value is a status.
#[expect(
    clippy::not_unsafe_ptr_arg_deref,
    reason = "the export is the C-style call of the caller"
)]
pub extern "C" fn rm_edl_wasm_free(ptr: *mut u8, len: usize) -> i32 {
    let mut list = blocks();
    let Some(i) = list
        .iter()
        .position(|&(a, n)| a == ptr as usize && n == len)
    else {
        return RM_EDL_WASM_BAD_BLOCK;
    };
    list.swap_remove(i);
    drop(list);
    // SAFETY: the pair was made by `rm_edl_wasm_alloc` with this layout and is freed once.
    let layout = unsafe { Layout::from_size_align_unchecked(len, BLOCK_ALIGN) };
    // SAFETY: `ptr` is the start of a live block that `rm_edl_wasm_alloc` made with `layout`.
    unsafe { dealloc(ptr, layout) };
    RM_EDL_OK
}

/// The number of blocks in use.
#[unsafe(no_mangle)]
pub extern "C" fn rm_edl_wasm_blocks_in_use() -> usize {
    blocks().len()
}
