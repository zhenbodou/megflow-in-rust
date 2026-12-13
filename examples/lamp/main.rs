mod meter;

use meter::is_dark;

fn main() {
    println!("30 偏暗吗？{}", is_dark(30));
    println!("100 偏暗吗？{}", is_dark(100));
}
