use std::sync::Arc;

fn inspect(pixels: &[u8]) {
    println!("像素数 {}", pixels.len());
}

fn main() {
    let a = vec![20_u8, 40];
    inspect(&a);
    let b = a;
    inspect(&b);
    let shared = Arc::new(b);
    let other = Arc::clone(&shared);
    assert!(Arc::ptr_eq(&shared, &other));
    println!("持有者 {}", Arc::strong_count(&shared));
    drop(other);
    println!("持有者 {}", Arc::strong_count(&shared));
}
