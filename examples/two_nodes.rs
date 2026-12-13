use mini_flow::{bounded, drive, Envelope, Ports, Reorder, Transport};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (input, left_in) = bounded(1);
    let (left_out, right_in) = bounded(1);
    let (right_out, output) = bounded(1);

    let mut a = Ports::default();
    a.inputs.insert("inp".into(), left_in);
    a.outputs.insert("out".into(), left_out);
    let mut b = Ports::default();
    b.inputs.insert("inp".into(), right_in);
    b.outputs.insert("out".into(), right_out);

    let send = async move {
        for id in [2, 0, 1] {
            let mut message = Envelope::new(10_u64 + id);
            message.info_mut().partial_id = Some(id);
            input.send(message).await?;
        }
        input.close();
        anyhow::Ok(())
    };

    let read = async move {
        while let Some(item) = output.recv::<u64>().await? {
            println!("{:?} → {}", item.info().partial_id, item.msg);
        }
        anyhow::Ok(())
    };

    tokio::try_join!(
        send,
        drive(Box::new(Transport), a),
        drive(Box::<Reorder>::default(), b),
        read,
    )?;
    Ok(())
}
