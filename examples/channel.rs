use mini_flow::{bounded, Envelope};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (tx, rx) = bounded(1);
    let producer = async move {
        for n in 1..=3_u32 {
            println!("准备放 {n}");
            tx.send(Envelope::new(n)).await?;
            println!("已放入 {n}");
        }
        tx.close();
        anyhow::Ok(())
    };
    let consumer = async move {
        while let Some(item) = rx.recv::<u32>().await? {
            println!("取出 {}", item.msg);
        }
        anyhow::Ok(())
    };
    tokio::try_join!(producer, consumer)?;
    Ok(())
}
