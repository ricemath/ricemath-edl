# Uncertainty overflow handling (Rust)

No public signatures changed. The private propagation routine shared by the Rust uncertainty forms now skips zero-correlation terms and rescales a non-finite variance sum before taking its square root. If the scale or normalized sum is not finite, the call returns the existing unavailable result.

The regression test checks the requested zero-deviation case (standard deviation 1), the large negatively correlated case (standard deviation 1e200 within floating-point rounding), and an ordinary independent case (standard deviation 5). These tests measure the direct propagation routine used by the public forms.

This change does not alter the plain API or its pinned result table. It does not change uncertainty formulas in languages other than Go; Go’s shared propagation routine received the same correction.
