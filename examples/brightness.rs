fn main() {
    let left = 80;
    let right = 120;
    let total = left + right;
    let value = total / 2;
    println!("平均亮度是 {value}");

    if value < 100 {
        println!("偏暗");
    } else {
        println!("正常");
    }
}
