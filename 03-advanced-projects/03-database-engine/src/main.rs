use rf_database_engine::Engine;

fn main() {
    let mut engine = Engine::default();
    let mut initial = engine.begin();
    initial.set("theme", "light");
    engine.commit(initial).unwrap();
    let snapshot = engine.begin();
    let mut update = engine.begin();
    update.set("theme", "dark");
    engine.commit(update).unwrap();
    println!(
        "Original transaction sees {:?}",
        engine.get(&snapshot, "theme")
    );
}
