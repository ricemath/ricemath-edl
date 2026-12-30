//! Each function of the row EDL-UNCERTAIN-REST-1 has a form or a reason in the list.

const LIST: &str = include_str!("../docs/number-forms-reasons.tsv");

const NAMES: [&str; 11] = [
    "entry::ballistic_peak_deceleration_g_with",
    "heating::fay_riddell_heat_flux_with",
    "heating::radiative_heat_flux_venus_with",
    "heating::radiative_equilibrium_temperature_with",
    "parachute::opening_load_g_with",
    "plasma::plasma_refractive_index_with",
    "entry::ballistic_peak_with_surface",
    "entry::entry_rates",
    "entry::integrate_entry",
    "parachute::within_deployment_limits",
    "parachute::landing_ellipse",
];

#[test]
fn each_function_has_a_form_or_a_reason() {
    for name in NAMES {
        let line = LIST
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{name}: no line in the list"));
        let reason = line.split('\t').nth(1).unwrap_or("");
        assert!(
            reason.starts_with("form: ") || reason.starts_with("uncertain: "),
            "{name}: {reason}"
        );
    }
}

#[test]
fn each_named_form_exists_in_the_source() {
    let sources = [
        include_str!("../src/entry.rs"),
        include_str!("../src/heating.rs"),
        include_str!("../src/parachute.rs"),
        include_str!("../src/plasma.rs"),
    ];
    for line in LIST.lines().filter(|l| l.contains("\tform: ")) {
        let form = line
            .split("form: ")
            .nth(1)
            .unwrap()
            .split(' ')
            .next()
            .unwrap();
        assert!(
            sources.iter().any(|s| s.contains(form)),
            "{form}: not in the source"
        );
    }
}
