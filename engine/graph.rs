use crate::*;
use anyhow::{anyhow, ensure, Context, Result};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};
use tokio::task::{JoinHandle, JoinSet};

// ANCHOR: registry
type Factory = Box<dyn Fn(&NodeSpec) -> Result<Box<dyn Actor>>>;
struct Entry {
    inputs: Vec<String>,
    outputs: Vec<String>,
    factory: Factory,
}

pub struct Builder {
    text: String,
    registry: HashMap<String, Entry>,
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder {
    pub fn new() -> Self {
        Self {
            text: String::new(),
            registry: HashMap::new(),
        }
        .register("Bcast", &["inp"], &["out:0", "out:1"], |_| {
            Ok(Box::new(Bcast))
        })
        .register("Transport", &["inp"], &["out"], |_| Ok(Box::new(Transport)))
        .register("Transform", &["inp"], &["out"], |_| Ok(Box::new(Transport)))
        .register("Reorder", &["inp"], &["out"], |_| {
            Ok(Box::<Reorder>::default())
        })
        .register("Demux", &["inp"], &["out:0", "out:1"], |_| {
            Ok(Box::new(Demux))
        })
    }

    pub fn register(
        mut self,
        ty: &str,
        inputs: &[&str],
        outputs: &[&str],
        create: impl Fn(&NodeSpec) -> Result<Box<dyn Actor>> + 'static,
    ) -> Self {
        let names = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
        self.registry.insert(
            ty.into(),
            Entry {
                inputs: names(inputs),
                outputs: names(outputs),
                factory: Box::new(create),
            },
        );
        self
    }

    pub fn template(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn template_file(self, path: impl AsRef<Path>) -> Result<Self> {
        Ok(self.template(std::fs::read_to_string(path)?))
    }
}
// ANCHOR_END: registry

// ANCHOR: jobs
enum Job {
    Node(String, Box<dyn Actor>, Ports),
    Broadcast(Receiver, Vec<Sender>),
}

impl Job {
    async fn run(self) -> Result<()> {
        match self {
            Self::Node(name, actor, ports) => drive(actor, ports)
                .await
                .with_context(|| format!("节点 {name}")),
            Self::Broadcast(rx, outputs) => {
                while let Some(msg) = rx.recv_any().await {
                    for tx in &outputs {
                        tx.send_any(msg.clone()).await?;
                    }
                }
                Ok(())
            }
        }
    }
}

#[derive(Default)]
pub struct Graph {
    inputs: HashMap<String, Sender>,
    outputs: HashMap<String, Receiver>,
    jobs: Vec<Job>,
}

impl Graph {
    pub fn input(&mut self, name: &str) -> Option<Sender> {
        self.inputs.remove(name)
    }
    pub fn output(&mut self, name: &str) -> Option<Receiver> {
        self.outputs.remove(name)
    }

    pub fn start(self) -> JoinHandle<Result<()>> {
        tokio::spawn(async move {
            let mut tasks = JoinSet::new();
            for job in self.jobs {
                tasks.spawn(job.run());
            }
            while let Some(done) = tasks.join_next().await {
                done??;
            }
            Ok(())
        })
    }
}
// ANCHOR_END: jobs

// ANCHOR: wire
fn distribute(rx: Receiver, count: usize, cap: usize, jobs: &mut Vec<Job>) -> Vec<Receiver> {
    if count == 1 {
        return vec![rx];
    }
    let (senders, receivers) = (0..count).map(|_| bounded(cap)).unzip();
    jobs.push(Job::Broadcast(rx, senders));
    receivers
}

#[derive(Default)]
struct Wiring {
    readers: HashMap<String, Receiver>,
    writers: HashMap<String, Sender>,
}

impl Wiring {
    fn connect(
        &mut self,
        names: &[String],
        cap: usize,
        mut outside: Ports,
        jobs: &mut Vec<Job>,
        valid: &HashMap<String, bool>,
    ) -> Result<()> {
        ensure!(cap > 0, "容量必须大于零");
        let mut sources = Vec::new();
        let mut targets = Vec::new();
        for name in names {
            match valid
                .get(name)
                .with_context(|| format!("未知端口 {name}"))?
            {
                true => targets.push(name),
                false => sources.push(name),
            }
        }
        let input = outside.inputs.drain().next().map(|(_, v)| v);
        let output = outside.outputs.drain().next().map(|(_, v)| v);
        ensure!(!targets.is_empty() || output.is_some(), "缺少接收端");
        ensure!(!sources.is_empty() || input.is_some(), "缺少发送端");
        ensure!(
            input.is_none() || sources.is_empty(),
            "图输入只能连接节点输入"
        );
        ensure!(
            output.is_none() || targets.is_empty(),
            "图输出只能连接节点输出"
        );
        let (tx, rx) = bounded(cap);
        let writer = output.unwrap_or(tx);
        for name in sources {
            ensure!(
                self.writers.insert(name.clone(), writer.clone()).is_none(),
                "重复接线 {name}"
            );
        }
        if !targets.is_empty() {
            let receivers = distribute(input.unwrap_or(rx), targets.len(), cap, jobs);
            for (name, reader) in targets.into_iter().zip(receivers) {
                ensure!(
                    self.readers.insert(name.clone(), reader).is_none(),
                    "重复接线 {name}"
                );
            }
        }
        Ok(())
    }

    fn take(&mut self, name: &str, inputs: &[String], outputs: &[String]) -> Result<Ports> {
        let mut ports = Ports::default();
        for key in inputs {
            let full = format!("{name}:{key}");
            ports.inputs.insert(
                key.clone(),
                self.readers
                    .remove(&full)
                    .with_context(|| format!("未接线 {full}"))?,
            );
        }
        for key in outputs {
            let full = format!("{name}:{key}");
            ports.outputs.insert(
                key.clone(),
                self.writers
                    .remove(&full)
                    .with_context(|| format!("未接线 {full}"))?,
            );
        }
        Ok(ports)
    }
}
// ANCHOR_END: wire

// ANCHOR: build
impl Builder {
    pub fn build(self) -> Result<Graph> {
        let cfg: Config = toml::from_str(&self.text)?;
        let mut specs = HashMap::new();
        for spec in cfg.graphs {
            ensure!(
                !self.registry.contains_key(&spec.name),
                "图名与节点类型冲突"
            );
            ensure!(specs.insert(spec.name.clone(), spec).is_none(), "重复图名");
        }
        let main = specs.get(&cfg.main).context("找不到主图")?;
        let mut graph = Graph::default();
        let mut boundary = Ports::default();
        for b in &main.inputs {
            ensure!(b.cap > 0, "容量必须大于零");
            let (tx, rx) = bounded(b.cap);
            graph.inputs.insert(b.name.clone(), tx);
            boundary.inputs.insert(b.name.clone(), rx);
        }
        for b in &main.outputs {
            ensure!(b.cap > 0, "容量必须大于零");
            let (tx, rx) = bounded(b.cap);
            graph.outputs.insert(b.name.clone(), rx);
            boundary.outputs.insert(b.name.clone(), tx);
        }
        self.expand(main, &specs, boundary, &mut graph.jobs, &mut Vec::new())?;
        Ok(graph)
    }
}
// ANCHOR_END: build

// ANCHOR: expand
impl Builder {
    fn expand(
        &self,
        spec: &GraphSpec,
        specs: &HashMap<String, GraphSpec>,
        mut boundary: Ports,
        jobs: &mut Vec<Job>,
        stack: &mut Vec<String>,
    ) -> Result<()> {
        ensure!(!stack.contains(&spec.name), "递归子图 {}", spec.name);
        stack.push(spec.name.clone());
        let mut valid = HashMap::new();
        let mut layouts = Vec::new();
        let mut names = HashSet::new();
        for node in &spec.nodes {
            ensure!(
                !node.name.contains(':') && names.insert(&node.name),
                "非法或重复节点 {}",
                node.name
            );
            let (ins, outs) = if let Some(entry) = self.registry.get(&node.ty) {
                (entry.inputs.clone(), entry.outputs.clone())
            } else {
                let sub = specs
                    .get(&node.ty)
                    .with_context(|| format!("未知节点类型 {}", node.ty))?;
                (
                    sub.inputs.iter().map(|b| b.name.clone()).collect(),
                    sub.outputs.iter().map(|b| b.name.clone()).collect(),
                )
            };
            for (keys, is_input) in [(&ins, true), (&outs, false)] {
                for key in keys {
                    ensure!(
                        valid
                            .insert(format!("{}:{key}", node.name), is_input)
                            .is_none(),
                        "重复端口 {key}"
                    );
                }
            }
            layouts.push((ins, outs));
        }

        let mut wiring = Wiring::default();
        for b in &spec.inputs {
            let mut end = Ports::default();
            end.inputs.insert(
                b.name.clone(),
                boundary.inputs.remove(&b.name).context("重复图输入")?,
            );
            wiring.connect(&b.ports, b.cap, end, jobs, &valid)?;
        }
        for b in &spec.outputs {
            let mut end = Ports::default();
            end.outputs.insert(
                b.name.clone(),
                boundary.outputs.remove(&b.name).context("重复图输出")?,
            );
            wiring.connect(&b.ports, b.cap, end, jobs, &valid)?;
        }
        for c in &spec.connections {
            wiring.connect(&c.ports, c.cap, Ports::default(), jobs, &valid)?;
        }
        check_cycles(spec, &valid)?;
        for (node, (ins, outs)) in spec.nodes.iter().zip(layouts) {
            let ports = wiring.take(&node.name, &ins, &outs)?;
            let count = node.cloned.unwrap_or(1);
            ensure!(count > 0, "cloned 必须大于零");
            for index in 0..count {
                if let Some(entry) = self.registry.get(&node.ty) {
                    let actor =
                        (entry.factory)(node).with_context(|| format!("创建 {}", node.name))?;
                    jobs.push(Job::Node(
                        format!("{}#{}", node.name, index),
                        actor,
                        ports.clone(),
                    ));
                } else {
                    self.expand(&specs[&node.ty], specs, ports.clone(), jobs, stack)?;
                }
            }
        }
        stack.pop();
        Ok(())
    }
}
// ANCHOR_END: expand

// ANCHOR: cycles
fn check_cycles(spec: &GraphSpec, valid: &HashMap<String, bool>) -> Result<()> {
    let mut deps: HashMap<_, HashSet<_>> = spec
        .nodes
        .iter()
        .map(|n| (n.name.as_str(), HashSet::new()))
        .collect();
    for conn in &spec.connections {
        let owner = |s: &String| s.split(':').next().unwrap().to_owned();
        for target in conn.ports.iter().filter(|s| valid[*s]) {
            for source in conn.ports.iter().filter(|s| !valid[*s]) {
                deps.get_mut(owner(target).as_str())
                    .unwrap()
                    .insert(owner(source));
            }
        }
    }
    while !deps.is_empty() {
        let ready = deps
            .iter()
            .find(|(_, parents)| parents.is_empty())
            .map(|(&name, _)| name)
            .ok_or_else(|| anyhow!("图中存在环"))?;
        deps.remove(ready);
        for parents in deps.values_mut() {
            parents.remove(ready);
        }
    }
    Ok(())
}
// ANCHOR_END: cycles

// ANCHOR: wire_test
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn one_wire() -> Result<()> {
        let valid = HashMap::from([("a:out".to_string(), false), ("b:inp".to_string(), true)]);
        let mut wiring = Wiring::default();
        let mut jobs = vec![];
        wiring.connect(
            &["b:inp".into(), "a:out".into()],
            1,
            Ports::default(),
            &mut jobs,
            &valid,
        )?;
        let a = wiring.take("a", &[], &["out".into()])?;
        let b = wiring.take("b", &["inp".into()], &[])?;
        a.outputs["out"].send(Envelope::new(16_u32)).await?;
        let item = b.inputs["inp"].recv::<u32>().await?.unwrap();
        assert_eq!(*item.msg, 16);
        assert!(jobs.is_empty());
        Ok(())
    }
}
// ANCHOR_END: wire_test
