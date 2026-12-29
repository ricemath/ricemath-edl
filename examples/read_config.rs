//! Reads `ricemath.yml` (or the file named by the first argument) and applies it to the settings.
#![expect(clippy::print_stdout, reason = "an example prints its result")]

use ricemath_edl::Settings;

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "ricemath.yml".to_owned());
    let mut settings = Settings::DEFAULT;
    match std::fs::read_to_string(&path) {
        Ok(text) => match settings.apply_yaml(&text) {
            Ok(n) => println!("applied {n} lines from {path}"),
            Err(e) => println!("{path}: {e}"),
        },
        Err(e) => println!("no config read ({e}): using the defaults"),
    }
    println!(
        "speed of light: {}",
        settings.constants.speed_of_light.value()
    );
    println!("fingerprint: {:016x}", settings.fingerprint());
}
