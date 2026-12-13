fn average(pixels: &[u8]) -> Option<u64> {
    if pixels.is_empty() {
        return None;
    }
    let mut sum = 0_u64;
    for &pixel in pixels {
        sum += u64::from(pixel);
    }
    Some(sum / pixels.len() as u64)
}

fn main() {
    let frames = [[20, 40], [80, 120], [160, 200]];
    for pixels in &frames {
        if let Some(value) = average(pixels) {
            let label = if value < 100 { "偏暗" } else { "正常" };
            println!("{value} {label}");
        }
    }
}
