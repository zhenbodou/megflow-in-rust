fn main() {
    let names = ["log:inp", "judge:inp"];
    let numbered: Vec<_> = names.iter().enumerate().collect();
    println!("编号 {numbered:?}");

    let pairs = [(10, 11), (20, 21)];
    let (senders, readers): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
    println!("给广播任务 {senders:?}");

    for (name, reader) in names.into_iter().zip(readers) {
        println!("{name} 拿到 {reader}");
    }
}
