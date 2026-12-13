use std::collections::HashMap;

struct Counter {
    value: u64,
}

impl Counter {
    fn step(&mut self) -> u64 {
        self.value += 1;
        self.value
    }
}

fn make_counter() -> Counter {
    Counter { value: 0 }
}

fn main() {
    let mut factories = HashMap::new();
    factories.insert("Counter", make_counter);
    let make = factories.get("Counter").expect("没有登记这个名字");
    let mut a = make();
    let mut b = make();
    println!("甲第一次 {}", a.step());
    println!("甲第二次 {}", a.step());
    println!("乙第一次 {}", b.step());
}
