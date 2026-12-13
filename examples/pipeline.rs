fn average(pair: [u8; 2]) -> u64 {
    (u64::from(pair[0]) + u64::from(pair[1])) / 2
}

fn label(value: u64) -> &'static str {
    if value < 100 {
        "偏暗"
    } else {
        "正常"
    }
}

fn main() {
    let frames = [[20, 40], [80, 120], [160, 200]];
    for pixels in frames {
        let value = average(pixels);
        let status = label(value);
        println!("日志收到 {value}，判断结果是 {status}");
    }
}
