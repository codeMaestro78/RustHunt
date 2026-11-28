use rf_borrowing::*;

fn main() {
    let mut items = vec!["mug".into()];
    println!(
        "Previous first item: {:?}",
        append_item(&mut items, "tea".into())
    );
}
