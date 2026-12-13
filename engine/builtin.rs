use crate::{Actor, Ports, Sealed};
use anyhow::{ensure, Context, Result};
use async_trait::async_trait;
use std::collections::BTreeMap;

// ANCHOR: transport
pub struct Transport;

#[async_trait]
impl Actor for Transport {
    async fn exec(&mut self, ports: &Ports) -> Result<bool> {
        let Some(msg) = ports.inputs["inp"].recv_any().await else {
            return Ok(false);
        };
        ports.outputs["out"].send_any(msg).await?;
        Ok(true)
    }
}
// ANCHOR_END: transport

// ANCHOR: reorder
#[derive(Default)]
pub struct Reorder {
    next: u64,
    waiting: BTreeMap<u64, Sealed>,
}

#[async_trait]
impl Actor for Reorder {
    async fn exec(&mut self, ports: &Ports) -> Result<bool> {
        let Some(msg) = ports.inputs["inp"].recv_any().await else {
            ensure!(self.waiting.is_empty(), "缺少序号 {}", self.next);
            return Ok(false);
        };
        let id = msg.info().partial_id.context("缺少 partial_id")?;
        ensure!(
            id >= self.next && !self.waiting.contains_key(&id),
            "重复序号 {id}"
        );
        self.waiting.insert(id, msg);
        while let Some(item) = self.waiting.remove(&self.next) {
            ports.outputs["out"].send_any(item).await?;
            self.next = self.next.checked_add(1).context("序号溢出")?;
        }
        Ok(true)
    }
}
// ANCHOR_END: reorder

pub struct Demux;

#[async_trait]
impl Actor for Demux {
    async fn exec(&mut self, ports: &Ports) -> Result<bool> {
        let Some(msg) = ports.inputs["inp"].recv_any().await else {
            return Ok(false);
        };
        let addr = msg.info().to_addr.context("缺少 to_addr")?;
        let port = format!("out:{addr}");
        ports
            .outputs
            .get(&port)
            .context("未知目的地址")?
            .send_any(msg)
            .await?;
        Ok(true)
    }
}

pub struct Bcast;

#[async_trait]
impl Actor for Bcast {
    async fn exec(&mut self, ports: &Ports) -> Result<bool> {
        let Some(msg) = ports.inputs["inp"].recv_any().await else {
            return Ok(false);
        };
        for output in ports.outputs.values() {
            output.send_any(msg.clone()).await?;
        }
        Ok(true)
    }
}
