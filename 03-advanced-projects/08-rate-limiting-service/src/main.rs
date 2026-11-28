use rf_rate_limiting_service::Limiter;

fn main() {
    let limiter = Limiter::new(1.try_into().unwrap(), 10.try_into().unwrap());
    for tick in [0, 1, 10, 11] {
        println!("{tick}: {}", limiter.admit("preview", tick));
    }
}
