use nusb::MaybeFuture;

fn main() {
    env_logger::init();
    loop {
        for dev in nusb::list_devices().wait().unwrap() {
            if dev.vendor_id() == 0x2bdf {
                println!("{:#?}", dev);
            }
        }
        println!();
        std::thread::sleep(std::time::Duration::from_millis(1000));
    }
}
