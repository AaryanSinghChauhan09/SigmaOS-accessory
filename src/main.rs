use accessory::*;
use std::collections::BTreeMap;
use std::path::Path;

fn main() {
    let devs = scan(Path::new("/"));
    println!("usb devices: {}", devs.len());
    let mut classes: BTreeMap<&str, usize> = BTreeMap::new();
    for d in &devs {
        *classes.entry(class_name(d.dev_class)).or_default() += 1;
    }
    for (c, n) in &classes {
        println!("  {c}: {n}");
    }
    for d in devs.iter().filter(|d| !d.product.is_empty()).take(15) {
        println!(
            "  {} {:>4}:{:<4} {} ({})",
            d.name,
            d.vid,
            d.pid,
            d.product,
            class_name(d.dev_class)
        );
    }
}
