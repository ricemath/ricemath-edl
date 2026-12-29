//! The memory calls and the settings calls on the host: a wrong length is a status, not a trap.
#![expect(
    clippy::multiple_unsafe_ops_per_block,
    clippy::cast_ptr_alignment,
    reason = "the test reads blocks of the module memory as the C records"
)]
use ricemath_edl_wasm::*;

#[test]
fn alloc_free_roundtrip_and_wrong_length() {
    let before = rm_edl_wasm_blocks_in_use();
    let p = rm_edl_wasm_alloc(100);
    assert!(!p.is_null());
    assert_eq!(p as usize % BLOCK_ALIGN, 0);
    assert_eq!(rm_edl_wasm_blocks_in_use(), before + 1);
    assert_eq!(rm_edl_wasm_free(p, 99), RM_EDL_WASM_BAD_BLOCK);
    assert_eq!(
        rm_edl_wasm_free(core::ptr::null_mut(), 100),
        RM_EDL_WASM_BAD_BLOCK
    );
    assert_eq!(rm_edl_wasm_blocks_in_use(), before + 1);
    assert_eq!(rm_edl_wasm_free(p, 100), RM_EDL_OK);
    assert_eq!(
        rm_edl_wasm_free(p, 100),
        RM_EDL_WASM_BAD_BLOCK,
        "double free"
    );
    assert_eq!(rm_edl_wasm_blocks_in_use(), before);
}

#[test]
fn bad_sizes_give_null() {
    assert!(rm_edl_wasm_alloc(0).is_null());
    assert!(rm_edl_wasm_alloc(BLOCK_MAX + 1).is_null());
    assert!(rm_edl_wasm_alloc(usize::MAX).is_null());
}

#[test]
fn settings_block_from_alloc_takes_config_text() {
    assert!(rm_edl_settings_align() <= BLOCK_ALIGN);
    let n = rm_edl_settings_size();
    let p = rm_edl_wasm_alloc(n);
    let s = p.cast::<ricemath_edl::Settings>();
    // SAFETY: the block has the size and alignment of the settings; the text is valid for its length.
    unsafe {
        assert_eq!(rm_edl_settings_default(s, core::ptr::null_mut()), RM_EDL_OK);
        let text = b"edl:\n  constants.speed_of_light: 299792458\n";
        let mut applied = 0usize;
        assert_eq!(
            rm_edl_settings_apply_yaml(
                s,
                text.as_ptr(),
                text.len(),
                &raw mut applied,
                core::ptr::null_mut()
            ),
            RM_EDL_OK
        );
        assert_eq!(applied, 1);
        let mut size = 0usize;
        let st = rm_edl_settings_yaml(
            s,
            core::ptr::null_mut(),
            0,
            &raw mut size,
            core::ptr::null_mut(),
        );
        assert_eq!(st, RM_EDL_OK);
        assert!(size > 0);
    }
    assert_eq!(rm_edl_wasm_free(p, n), RM_EDL_OK);
}
