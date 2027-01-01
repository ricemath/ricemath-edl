"""Generate sampling ranges chosen for the random-check task, not reference results.

These are test domains, not measured constants. Separate enthalpy/pressure intervals
keep edge values above wall/free-stream values without post-draw sorting.
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# Name, lower bound, upper bound, sampling kind. All bounds are test policy.
DOMAINS = """
heat_load_j_per_m2 1e4 1e8 log
effective_heat_of_ablation_j_per_kg 1e5 1e8 log
rho_e_kg_per_m3 0.001 1 log
mu_e_pa_s 0.00001 0.001 log
rho_w_kg_per_m3 0.001 1 log
mu_w_pa_s 0.00001 0.001 log
h_e_j_per_kg 1e6 1e8 log
h_w_j_per_kg 1e3 1e5 log
h_dissociation_j_per_kg 1e3 1e6 log
prandtl 0.2 2 real
lewis 0.2 2 real
velocity_gradient_per_s 10 10000 log
nose_radius_m 0.2 0.75 real
edge_pressure_pa 1000 1000000 log
free_stream_pressure_pa 1 100 real
edge_density_kg_per_m3 0.001 1 log
heat_flux_w_per_m2 100 100000000 log
emissivity 0.1 1 real
density_kg_per_m3 0.00001 2 log
speed_m_per_s 1000 12000 log
mach 1.1 30 log
a 0.01 1 log
b -10 10 real
drag_area_m2 0.1 1000 log
drag_coefficient 0.1 3 log
mass_kg 1 10000 log
gravity_m_per_s2 1 25 real
rate_m_per_s 1 200 log
fill_constant 1 20 real
nominal_diameter_m 0.1 50 log
dynamic_pressure_pa 1 100000 log
opening_load_factor 0.1 3 real
load_reduction_factor 0.1 1 real
frequency_hz 1e6 1e11 log
temperature_k 3000 20000 real
electron_density_per_m3 1e8 1e20 log
pressure_pa 100 1000000 log
ionization_energy_ev 1 30 real
partition_ratio 0.1 10 log
collision_frequency_per_s 1e4 1e12 log
thickness_m 0.001 100 log
"""


def main() -> None:
    """Read scalar parameter names from the header and emit explicit ranges."""
    import re  # noqa: PLC0415 -- this generator has no import-time work.

    domains = {cells[0]: cells[1:] for line in DOMAINS.strip().splitlines()
               if (cells := line.split())}
    header = (ROOT / "capi/include/ricemath_edl.h").read_text()
    output = ["function\tinput\tlow\thigh\tkind\treason\tcheck"]
    for name, params in re.findall(r"int32_t rm_edl_(\w+)\(([^;]*)\);", header):
        arguments = params.split(", ")
        numeric = r"double \w+|(?:double|int32_t) \*out_\w+|rm_edl_detail_t \*detail"
        if not all(re.fullmatch(numeric, p) for p in arguments):
            continue
        for param in arguments:
            match = re.fullmatch(r"double (\w+)", param)
            if match:
                key = match[1]
                reason = "test domain; independent uniform or log-uniform draw"
                if key in {"h_e_j_per_kg", "h_w_j_per_kg", "edge_pressure_pa",
                           "free_stream_pressure_pa"}:
                    reason = "disjoint intervals keep edge value above wall/free-stream"
                output.append("\t".join([name, key, *domains[key], reason, "standard"]))
    (ROOT / "tools/random_inputs.d/ranges.tsv").write_text("\n".join(output) + "\n")


if __name__ == "__main__":
    main()
