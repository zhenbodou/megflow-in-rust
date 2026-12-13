use anyhow::{Context, Result};
use async_trait::async_trait;
use mini_flow::{Actor, Builder, Envelope, Ports};

struct Source {
    next: u64,
    end: u64,
}

#[async_trait]
impl Actor for Source {
    async fn exec(&mut self, ports: &Ports) -> Result<bool> {
        if self.next >= self.end {
            return Ok(false);
        }
        let mut item = Envelope::new(self.next + 1);
        item.info_mut().partial_id = Some(self.next);
        ports.outputs["out"].send(item).await?;
        self.next += 1;
        Ok(true)
    }
}

#[derive(Default)]
struct Total(u64);

#[async_trait]
impl Actor for Total {
    async fn initialize(&mut self) -> Result<()> {
        println!("开始统计");
        Ok(())
    }

    async fn exec(&mut self, ports: &Ports) -> Result<bool> {
        let Some(item) = ports.inputs["inp"].recv::<u64>().await? else {
            return Ok(false);
        };
        self.0 = self.0.checked_add(*item.msg).context("总和溢出")?;
        Ok(true)
    }

    async fn finalize(&mut self, _: &Ports) -> Result<()> {
        println!("总和 {}", self.0);
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let graph = Builder::new()
        .register("Source", &[], &["out"], |spec| {
            let end = spec
                .args
                .get("end")
                .and_then(|n| n.as_integer())
                .context("需要 end")?;
            Ok(Box::new(Source {
                next: 0,
                end: end.try_into()?,
            }))
        })
        .register("Total", &["inp"], &[], |_| Ok(Box::<Total>::default()))
        .template(include_str!("../flows/lab.toml"))
        .build()?;
    graph.start().await??;
    Ok(())
}
