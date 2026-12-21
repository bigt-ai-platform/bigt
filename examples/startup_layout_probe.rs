fn main() {
    println!("entry_future_bytes={}", std::mem::size_of_val(&bigt::run()));
    println!(
        "wrapped_entry_future_bytes={}",
        std::mem::size_of_val(&async { bigt::run().await })
    );
    println!(
        "bus_event_bytes={}",
        std::mem::size_of::<bigt::bus::BusEvent>()
    );
}
