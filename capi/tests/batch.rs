//! Tests of the `_batch` exports: bits of the plain call, length error, bad element, 4 threads.
#![expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "the test calls the C functions with raw pointers"
)]

use ricemath_edl::{Settings, parachute};
use ricemath_edl_capi::batch::*;
use ricemath_edl_capi::*;

fn detail() -> RmEdlDetail {
    RmEdlDetail {
        kind: 0,
        argument: core::ptr::null(),
        argument_len: 0,
        reason: core::ptr::null(),
        reason_len: 0,
        line: 0,
        start: 0,
        end: 0,
    }
}

/// A settings block of the caller, from `rm_edl_settings_default`, with a `.yml` text applied.
fn block(yaml: &str) -> Vec<u64> {
    let mut b = vec![0_u64; rm_edl_settings_size().div_ceil(8)];
    let s = b.as_mut_ptr().cast::<Settings>();
    let mut d = detail();
    // SAFETY: `b` is aligned to 8 bytes and has the size of the block; the text pointer is valid.
    unsafe {
        assert_eq!(rm_edl_settings_default(s, &raw mut d), RM_EDL_OK);
        let mut n = 0;
        assert_eq!(
            rm_edl_settings_apply_yaml(s, yaml.as_ptr(), yaml.len(), &raw mut n, &raw mut d),
            RM_EDL_OK
        );
    }
    b
}

#[test]
fn descent_rate_batch_has_the_bits_of_the_plain_call() {
    let m: Vec<f64> = (1..=100).map(|i| f64::from(i) * 10.0).collect();
    let g = vec![9.80665; 100];
    let rho = vec![1.225; 100];
    let a: Vec<f64> = (1..=100).map(|i| f64::from(i) * 0.5).collect();
    let mut out = vec![0.0_f64; 100];
    let mut bad = usize::MAX;
    let mut d = detail();
    // SAFETY: all pointers are valid for 100 doubles.
    let st = unsafe {
        rm_edl_parachute_descent_rate_batch(
            m.as_ptr(),
            g.as_ptr(),
            rho.as_ptr(),
            a.as_ptr(),
            100,
            out.as_mut_ptr(),
            100,
            &raw mut bad,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_EDL_OK);
    assert_eq!(bad, usize::MAX);
    for i in 0..100 {
        let v = parachute::descent_rate(m[i], g[i], rho[i], a[i]).unwrap();
        assert_eq!(out[i].to_bits(), v.to_bits());
    }
}

#[test]
fn length_error_leaves_the_output_unchanged() {
    let x = [1.0_f64; 4];
    let mut out = [7.0_f64; 4];
    let mut d = detail();
    // SAFETY: all pointers are valid for the lengths given.
    let st = unsafe {
        rm_edl_parachute_canopy_diameter_batch(
            x.as_ptr(),
            x.as_ptr(),
            4,
            out.as_mut_ptr(),
            3,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_EDL_LENGTH_MISMATCH);
    assert_eq!(d.kind, RM_EDL_LENGTH_MISMATCH);
    assert_eq!(out, [7.0; 4]);
    // SAFETY: a null input pointer is reported, not read.
    let st = unsafe {
        rm_edl_parachute_canopy_diameter_batch(
            core::ptr::null(),
            x.as_ptr(),
            4,
            out.as_mut_ptr(),
            4,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(st, RM_EDL_NULL_POINTER);
    assert_eq!(out, [7.0; 4]);
}

#[test]
fn bad_element_gives_nan_status_and_index() {
    let drag_area = [40.0, -1.0, 40.0];
    let cd = [0.8; 3];
    let mut out = [0.0_f64; 3];
    let mut bad = 99;
    let mut d = detail();
    // SAFETY: all pointers are valid for 3 doubles.
    let st = unsafe {
        rm_edl_parachute_canopy_diameter_batch(
            drag_area.as_ptr(),
            cd.as_ptr(),
            3,
            out.as_mut_ptr(),
            3,
            &raw mut bad,
            &raw mut d,
        )
    };
    assert_eq!(st, RM_EDL_OUT_OF_RANGE);
    assert_eq!(bad, 1);
    assert!(out[1].is_nan() && out[0] > 0.0 && out[2] > 0.0);
}

#[test]
fn four_threads_with_own_settings_match_the_single_thread() {
    let yaml = "edl:\n  constants.speed_of_light: 3e8\n";
    let n: Vec<f64> = (1..=500).map(|i| f64::from(i) * 1e16).collect();
    let single = {
        let b = block(yaml);
        let mut out = vec![0.0_f64; n.len()];
        let mut d = detail();
        // SAFETY: the block is a settings block; the slices have `n.len()` doubles.
        let st = unsafe {
            rm_edl_plasma_plasma_frequency_batch(
                b.as_ptr().cast(),
                n.as_ptr(),
                n.len(),
                out.as_mut_ptr(),
                n.len(),
                core::ptr::null_mut(),
                &raw mut d,
            )
        };
        assert_eq!(st, RM_EDL_OK);
        out
    };
    std::thread::scope(|sc| {
        let hs: Vec<_> = (0..4)
            .map(|_| {
                sc.spawn(|| {
                    let b = block(yaml);
                    let mut out = vec![0.0_f64; n.len()];
                    let mut d = detail();
                    // SAFETY: as above; each thread owns its block and its output.
                    let st = unsafe {
                        rm_edl_plasma_plasma_frequency_batch(
                            b.as_ptr().cast(),
                            n.as_ptr(),
                            n.len(),
                            out.as_mut_ptr(),
                            n.len(),
                            core::ptr::null_mut(),
                            &raw mut d,
                        )
                    };
                    assert_eq!(st, RM_EDL_OK);
                    out
                })
            })
            .collect();
        for h in hs {
            let out = h.join().unwrap();
            assert!(
                out.iter()
                    .zip(&single)
                    .all(|(a, b)| a.to_bits() == b.to_bits())
            );
        }
    });
}
