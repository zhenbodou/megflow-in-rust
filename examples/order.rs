use mini_flow::{bounded, drive, Envelope, Ports, Reorder};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (tx, inp) = bounded(3);
    let (out, rx) = bounded(3);
    let mut ports = Ports::default();
    ports.inputs.insert("inp".into(), inp);
    ports.outputs.insert("out".into(), out);

    for id in [2, 0, 1] {
        let mut item = Envelope::new(10_u64 + id);
        item.info_mut().partial_id = Some(id);
        tx.send(item).await?;
    }
    tx.close();
    drive(Box::<Reorder>::default(), ports).await?;

    while let Some(item) = rx.recv::<u64>().await? {
        println!("{:?} → {}", item.info().partial_id, item.msg);
    }
    Ok(())
}
