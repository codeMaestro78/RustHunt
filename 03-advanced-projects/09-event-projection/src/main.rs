use rf_event_projection::{Event, Projection};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let projection = Projection::default();
    projection
        .apply(&[Event::new("orders", 1, "warehouse", 12)])
        .map_err(|error| format!("projection failed: {error:?}"))?;
    println!(
        "{:?}",
        projection
            .snapshot()
            .map_err(|error| format!("snapshot failed: {error:?}"))?
    );
    Ok(())
}
