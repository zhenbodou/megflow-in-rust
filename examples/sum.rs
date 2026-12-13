use anyhow::{bail, ensure, Context, Result};
use async_trait::async_trait;
use mini_flow::{Actor, Builder, Envelope, Ports};

struct Add;

#[async_trait]
impl Actor for Add {
    async fn exec(&mut self, p: &Ports) -> Result<bool> {
        let (left, right) =
            tokio::try_join!(p.inputs["a"].recv::<u32>(), p.inputs["b"].recv::<u32>())?;
        match (left, right) {
            (Some(a), Some(b)) => {
                ensure!(a.info().partial_id == b.info().partial_id, "两路序号不一致");
                let sum = a.msg.checked_add(*b.msg).context("加法溢出")?;
                p.outputs["c"].send(a.map(|_| sum)).await?;
                Ok(true)
            }
            (None, None) => Ok(false),
            _ => bail!("两路长度不一致"),
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut graph = Builder::new()
        .register("BinaryOpr", &["a", "b"], &["c"], |_| Ok(Box::new(Add)))
        .template_file("flows/sum.toml")?
        .build()?;
    let input = graph.input("inp").unwrap();
    let output = graph.output("out").unwrap();
    let handle = graph.start();
    for n in 1..=3_u32 {
        let mut item = Envelope::new(n);
        item.info_mut().partial_id = Some(n.into());
        input.send(item).await?;
        let result = output.recv::<u32>().await?.context("提前结束")?;
        println!("{n} + {n} = {}", result.msg);
    }
    input.close();
    handle.await??;
    Ok(())
}
