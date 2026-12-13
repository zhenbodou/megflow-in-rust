use mini_flow::{bounded, drive, Envelope, Ports, Transport};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (input, rx) = bounded(1);
    let (tx, output) = bounded(1);
    let mut ports = Ports::default();
    ports.inputs.insert("inp".into(), rx);
    ports.outputs.insert("out".into(), tx);
    input.send(Envelope::new(16_u32)).await?;
    input.close();
    drive(Box::new(Transport), ports).await?;
    if let Some(msg) = output.recv::<u32>().await? {
        println!("{}", msg.msg);
    }
    Ok(())
}
