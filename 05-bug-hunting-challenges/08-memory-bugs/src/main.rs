use rf_memory_bugs::{consume, relocate};

fn main() {
    let mut buffer = b"123456".to_vec();
    relocate(&mut buffer, 0..4, 2).unwrap();
    println!("Moved: {}", String::from_utf8_lossy(&buffer));
    consume(&mut buffer, 3).unwrap();
    println!("Remaining: {}", String::from_utf8_lossy(&buffer));
}
