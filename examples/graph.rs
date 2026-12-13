use mini_flow::{Builder, Envelope};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut graph = Builder::new().template_file("flows/basic.toml")?.build()?;
    let input = graph.input("in").expect("图缺少 in");
    let output = graph.output("out").expect("图缺少 out");
    let handle = graph.start();

    let send = async move {
        for id in [2, 0, 1] {
            let mut msg = Envelope::new(10_u64 + id);
            msg.info_mut().partial_id = Some(id);
            input.send(msg).await?;
        }
        input.close();
        anyhow::Ok(())
    };
    let receive = async move {
        while let Some(msg) = output.recv::<u64>().await? {
            println!("{:?} → {}", msg.info().partial_id, msg.msg);
        }
        anyhow::Ok(())
    };
    let (sent, received, done) = tokio::join!(send, receive, handle);
    done??;
    sent?;
    received?;
    Ok(())
}
