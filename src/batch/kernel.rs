//! The kernel of the batch calls: the scalar loop that calls the plain function for each element.
//!
//! The scalar function is the definition. A kernel never changes the order of the operations of the plain
//! function, so each result element has the same bits as the plain call for that element.
#![expect(
    clippy::indexing_slicing,
    reason = "chunk indices are bounded by the loop limits"
)]

use super::{BatchError, ElementError};
use crate::error::Error;

/// The most elements that one chunk holds. A chunk lives on the stack.
pub(crate) const CHUNK: usize = 64;

/// Name of the kernel that the batch calls use. This version has the scalar kernel only.
///
/// ```
/// assert_eq!(ricemath_edl::batch::batch_kernel(), "scalar");
/// ```
#[must_use]
pub fn batch_kernel() -> &'static str {
    "scalar"
}

/// Run `f` for the elements `start..end` (at most [`CHUNK`]); return the first failure of the chunk.
fn scalar_chunk<const N: usize>(
    inputs: &[&[f64]; N],
    out: &mut [f64],
    start: usize,
    f: &impl Fn(&[f64; N]) -> Result<f64, Error>,
) -> Option<ElementError> {
    let mut first = None;
    let mut row = [0.0_f64; N];
    for (offset, slot) in out.iter_mut().enumerate() {
        let i = start + offset;
        for (cell, input) in row.iter_mut().zip(inputs.iter()) {
            *cell = input[i];
        }
        match f(&row) {
            Ok(value) => *slot = value,
            Err(error) => {
                *slot = f64::NAN;
                if first.is_none() {
                    first = Some(ElementError { index: i, error });
                }
            }
        }
    }
    first
}

/// Check the lengths, then run the scalar kernel over chunks of at most [`CHUNK`] elements.
pub(crate) fn run<const N: usize>(
    names: [&'static str; N],
    inputs: [&[f64]; N],
    out: &mut [f64],
    f: impl Fn(&[f64; N]) -> Result<f64, Error>,
) -> Result<Option<ElementError>, BatchError> {
    let expected = out.len();
    for (name, input) in names.iter().zip(inputs.iter()) {
        if input.len() != expected {
            return Err(BatchError::LengthMismatch {
                argument: name,
                expected,
                found: input.len(),
            });
        }
    }
    let mut first = None;
    let mut start = 0;
    for chunk in out.chunks_mut(CHUNK) {
        let size = chunk.len();
        let failure = scalar_chunk(&inputs, chunk, start, &f);
        if first.is_none() {
            first = failure;
        }
        start += size;
    }
    Ok(first)
}
