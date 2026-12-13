use anyhow::{anyhow, Result};
use std::{any::Any, sync::Arc};

#[derive(Clone, Default)]
pub struct EnvelopeInfo {
    pub partial_id: Option<u64>,
    pub from_addr: Option<u64>,
    pub to_addr: Option<u64>,
    pub transfer_addr: Option<u64>,
    pub tag: Option<String>,
    pub extra_data: Option<Arc<dyn Any + Send + Sync>>,
}

#[derive(Clone)]
pub struct Envelope<T> {
    info: Arc<EnvelopeInfo>,
    pub msg: T,
}

impl<T> Envelope<T> {
    pub fn new(msg: T) -> Self {
        Self {
            info: Arc::default(),
            msg,
        }
    }

    pub fn info(&self) -> &EnvelopeInfo {
        &self.info
    }

    pub fn info_mut(&mut self) -> &mut EnvelopeInfo {
        Arc::make_mut(&mut self.info)
    }

    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Envelope<U> {
        Envelope {
            info: self.info,
            msg: f(self.msg),
        }
    }
}

pub type Sealed = Envelope<Arc<dyn Any + Send + Sync>>;

impl<T: Any + Send + Sync> Envelope<T> {
    pub fn seal(self) -> Sealed {
        self.map(|value| Arc::new(value) as Arc<dyn Any + Send + Sync>)
    }
}

impl Sealed {
    pub fn typed<T: Any + Send + Sync>(self) -> Result<Envelope<Arc<T>>> {
        let msg = self
            .msg
            .downcast::<T>()
            .map_err(|_| anyhow!("消息类型不匹配，期待 {}", std::any::type_name::<T>()))?;
        Ok(Envelope {
            info: self.info,
            msg,
        })
    }
}
