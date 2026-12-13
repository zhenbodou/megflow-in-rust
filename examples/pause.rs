async fn double(n: u32) -> u32 {
    println!("开始计算 {n} × 2");
    n * 2
}

#[tokio::main]
async fn main() {
    let work = double(3);
    println!("已创建工作");
    let answer = work.await;
    println!("结果是 {answer}");
}
