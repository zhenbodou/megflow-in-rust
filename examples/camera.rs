use anyhow::{ensure, Context, Result};
use async_trait::async_trait;
use mini_flow::{Actor, Builder, Envelope, Ports, Receiver};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

// ANCHOR: mean
struct Mean(Arc<AtomicUsize>);

#[async_trait]
impl Actor for Mean {
    async fn exec(&mut self, ports: &Ports) -> Result<bool> {
        let Some(frame) = ports.inputs["inp"].recv::<Vec<u8>>().await? else {
            return Ok(false);
        };
        ensure!(!frame.msg.is_empty(), "空帧 {:?}", frame.info().partial_id);
        let value = frame
            .map(|pixels| pixels.iter().copied().map(u64::from).sum::<u64>() / pixels.len() as u64);
        self.0.fetch_add(1, Ordering::Relaxed);
        ports.outputs["out"].send(value).await?;
        Ok(true)
    }
}
// ANCHOR_END: mean

// ANCHOR: threshold
struct Threshold(u64);

#[async_trait]
impl Actor for Threshold {
    async fn exec(&mut self, ports: &Ports) -> Result<bool> {
        let Some(value) = ports.inputs["inp"].recv::<u64>().await? else {
            return Ok(false);
        };
        let label = value.map(|n| if *n < self.0 { "偏暗" } else { "正常" });
        ports.outputs["out"].send(label).await?;
        Ok(true)
    }
}
// ANCHOR_END: threshold

// ANCHOR: run
async fn collect<T: Clone + Send + Sync + 'static>(rx: Receiver) -> Result<Vec<T>> {
    let mut values = Vec::new();
    while let Some(item) = rx.recv::<T>().await? {
        values.push((*item.msg).clone());
    }
    Ok(values)
}

#[tokio::main]
async fn main() -> Result<()> {
    let count = Arc::new(AtomicUsize::new(0));
    let shared = count.clone();
    let mut graph = Builder::new()
        .register("Mean", &["inp"], &["out"], move |_| {
            Ok(Box::new(Mean(shared.clone())))
        })
        .register("Threshold", &["inp"], &["out"], |spec| {
            let n = spec
                .args
                .get("limit")
                .and_then(|v| v.as_integer())
                .context("limit 需要整数")?;
            Ok(Box::new(Threshold(n.try_into()?)))
        })
        .template_file("flows/camera.toml")?
        .build()?;
    let input = graph.input("in").unwrap();
    let log = graph.output("log").unwrap();
    let status = graph.output("status").unwrap();
    let handle = graph.start();
    let send = async move {
        for (id, pixels) in [[20_u8, 40], [80, 120], [160, 200]].into_iter().enumerate() {
            let mut frame = Envelope::new(pixels.to_vec());
            frame.info_mut().partial_id = Some(id as u64);
            input.send(frame).await?;
        }
        input.close();
        anyhow::Ok(())
    };
    let (sent, values, labels, done) = tokio::join!(
        send,
        collect::<u64>(log),
        collect::<&'static str>(status),
        handle
    );
    done??;
    sent?;
    println!(
        "平均亮度 {:?}，判断 {:?}，计算 {} 次",
        values?,
        labels?,
        count.load(Ordering::Relaxed)
    );
    Ok(())
}
// ANCHOR_END: run
