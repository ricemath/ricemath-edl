use ricemath_edl::*;
#[test]
fn probe() {
    let key = "constants.gravitational_constant";
    let mut s = Settings::DEFAULT;
    let t = std::time::Instant::now();
    s.set_fraction(key, 123456, 654321).unwrap();
    eprintln!("fraction {:?}", t.elapsed());
    let y = s.yaml().to_string();
    eprintln!("yaml {:?}\n{}", t.elapsed(), &y[..300]);
    let a = Settings::from_yaml(&y);
    eprintln!("from {:?} {:?}", t.elapsed(), a.is_ok());
}
