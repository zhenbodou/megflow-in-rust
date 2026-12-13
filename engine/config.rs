use serde::Deserialize;
use toml::Table;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub main: String,
    pub graphs: Vec<GraphSpec>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphSpec {
    pub name: String,
    pub nodes: Vec<NodeSpec>,
    #[serde(default)]
    pub inputs: Vec<Boundary>,
    #[serde(default)]
    pub outputs: Vec<Boundary>,
    #[serde(default)]
    pub connections: Vec<Connection>,
}

#[derive(Deserialize)]
pub struct NodeSpec {
    pub name: String,
    pub ty: String,
    pub cloned: Option<usize>,
    #[serde(flatten)]
    pub args: Table,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boundary {
    pub name: String,
    pub cap: usize,
    pub ports: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Connection {
    pub cap: usize,
    pub ports: Vec<String>,
}
