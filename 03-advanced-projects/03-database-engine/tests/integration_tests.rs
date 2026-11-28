use rf_database_engine::{Engine, Error};

fn existing() -> Engine {
    let mut engine = Engine::default();
    let mut initial = engine.begin();
    initial.set("theme", "light");
    engine.commit(initial).unwrap();
    engine
}

#[test]
fn concurrent_reader() {
    let mut engine = existing();
    let reader = engine.begin();
    let mut writer = engine.begin();
    writer.set("theme", "dark");
    engine.commit(writer).unwrap();
    assert_eq!(engine.get(&reader, "theme"), Some("light"));
    assert_eq!(engine.get(&engine.begin(), "theme"), Some("dark"));
}

#[test]
fn stale_settings_update() {
    let mut engine = existing();
    let mut stale = engine.begin();
    stale.set("other", "uncommitted");
    stale.set("theme", "sepia");
    let mut retire = engine.begin();
    retire.delete("theme");
    engine.commit(retire).unwrap();
    assert_eq!(engine.commit(stale), Err(Error::Conflict));
    let current = engine.begin();
    assert_eq!(engine.get(&current, "other"), None);
    assert_eq!(engine.get(&current, "theme"), None);
}

#[test]
fn own_writes_and_disjoint_commits() {
    let mut engine = existing();
    let mut first = engine.begin();
    first.delete("theme");
    assert_eq!(engine.get(&first, "theme"), None);
    let mut second = engine.begin();
    second.set("font", "sans");
    assert_eq!(engine.get(&second, "font"), Some("sans"));
    engine.commit(first).unwrap();
    engine.commit(second).unwrap();
    assert_eq!(engine.get(&engine.begin(), "font"), Some("sans"));
}
