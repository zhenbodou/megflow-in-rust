use crate::{Envelope, Sealed};
use anyhow::{Context, Result};
use async_trait::async_trait;
use std::{any::Any, collections::HashMap, sync::Arc};

// ANCHOR: channel
#[derive(Clone)]
pub struct Sender(async_channel::Sender<Sealed>);
#[derive(Clone)]
pub struct Receiver(async_channel::Receiver<Sealed>);

pub fn bounded(cap: usize) -> (Sender, Receiver) {
    let (tx, rx) = async_channel::bounded(cap);
    (Sender(tx), Receiver(rx))
}

impl Sender {
    pub async fn send<T: Any + Send + Sync>(&self, message: Envelope<T>) -> Result<()> {
        self.send_any(message.seal()).await
    }

    pub async fn send_any(&self, message: Sealed) -> Result<()> {
        self.0.send(message).await.context("下游已关闭")
    }

    pub fn close(&self) {
        self.0.close();
    }
}

impl Receiver {
    pub async fn recv_any(&self) -> Option<Sealed> {
        self.0.recv().await.ok()
    }

    pub async fn recv<T: Any + Send + Sync>(&self) -> Result<Option<Envelope<Arc<T>>>> {
        self.recv_any().await.map(Sealed::typed).transpose()
    }
}
// ANCHOR_END: channel

// ANCHOR: actor
#[derive(Default, Clone)]
pub struct Ports {
    pub inputs: HashMap<String, Receiver>,
    pub outputs: HashMap<String, Sender>,
}

#[async_trait]
pub trait Actor: Send {
    async fn initialize(&mut self) -> Result<()> {
        Ok(())
    }
    // true 请求下一轮，false 表示本实例已经结束。
    async fn exec(&mut self, ports: &Ports) -> Result<bool>;
    async fn finalize(&mut self, _ports: &Ports) -> Result<()> {
        Ok(())
    }
}

pub async fn drive(mut actor: Box<dyn Actor>, ports: Ports) -> Result<()> {
    actor.initialize().await?;
    loop {
        match actor.exec(&ports).await {
            Ok(true) => continue,
            Ok(false) => return actor.finalize(&ports).await,
            Err(error) => {
                let _ = actor.finalize(&ports).await;
                return Err(error);
            }
        }
    }
}
// ANCHOR_END: actor
