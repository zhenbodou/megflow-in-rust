use mini_flow::Config;

fn main() -> anyhow::Result<()> {
    let text = include_str!("../flows/basic.toml");
    let config: Config = toml::from_str(text)?;
    for graph in config.graphs {
        for node in graph.nodes {
            println!(
                "{} / {} = {} × {}",
                graph.name,
                node.name,
                node.ty,
                node.cloned.unwrap_or(1)
            );
        }
    }
    Ok(())
}
