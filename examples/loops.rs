fn main() {
    let pixels = [20, 40, 90];
    let mut total = 0;
    for pixel in pixels {
        total += pixel;
        println!("刚读到 {pixel}，现在总和是 {total}");
    }
    let count = pixels.len() as i32;
    println!("平均亮度是 {}", total / count);
}
