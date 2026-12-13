use anyhow::Result;
use mini_flow::*;
use tokio::time::{timeout, Duration};

const BASIC: &str = include_str!("../flows/basic.toml");
const ROUTE: &str = r#"
main="g"
[[graphs]]
name="g"
nodes=[{name="r",ty="Demux"}]
inputs=[{name="in",cap=1,ports=["r:inp"]}]
outputs=[
 {name="a",cap=1,ports=["r:out:0"]},
 {name="b",cap=1,ports=["r:out:1"]}
]
"#;

#[test]
fn bad_config() {
    for (text, why) in [
        (BASIC.replace("a:inp", "a:bad"), "未知端口"),
        (BASIC.replace("cap = 1", "cap = 0"), "容量"),
        (BASIC.replace("cloned = 2", "cloned = 0"), "cloned"),
        (BASIC.replace("Transport", "Missing"), "未知节点类型"),
        (BASIC.replace("a:out", "a:inp"), "缺少发送端"),
        (BASIC.replace("Transport", "Example").replace("a:inp","a:in"),"递归子图"),
        (BASIC.replace("b:inp", "a:inp"), "重复接线"),
        (String::from("main='g'\n[[graphs]]\nname='g'\nnodes=[{name='x',ty='Transport'}]\nconnections=[{cap=1,ports=['x:out','x:inp']}]"),"存在环"),
    ] {
        let error = Builder::default().template(text).build().err().unwrap();
        assert!(error.to_string().contains(why),"{why}: {error}");
    }
}

#[tokio::test]
async fn backpressure_and_close() -> Result<()> {
    let (tx, rx) = bounded(1);
    tx.send(Envelope::new(7_u32)).await?;
    assert!(
        timeout(Duration::from_millis(10), tx.send(Envelope::new(8_u32)))
            .await
            .is_err()
    );
    tx.close();
    assert_eq!(*rx.recv::<u32>().await?.unwrap().msg, 7);
    assert!(rx.recv_any().await.is_none());
    Ok(())
}

async fn batch(ids: Vec<u64>) -> Result<Vec<u64>> {
    let mut graph = Builder::new().template(BASIC).build()?;
    let tx = graph.input("in").unwrap();
    let rx = graph.output("out").unwrap();
    let task = graph.start();
    let send = async move {
        for id in ids {
            let mut msg = Envelope::new(id);
            msg.info_mut().partial_id = Some(id);
            tx.send(msg).await?;
        }
        anyhow::Ok(())
    };
    let read = async move {
        let mut values = vec![];
        while let Some(item) = rx.recv::<u64>().await? {
            values.push(*item.msg);
        }
        anyhow::Ok(values)
    };
    let (a, b, c) = tokio::join!(send, read, task);
    c??;
    a?;
    b
}

#[tokio::test]
async fn cloned_reorder() -> Result<()> {
    let actual = timeout(Duration::from_secs(3), batch((0..100).rev().collect())).await??;
    assert_eq!(actual, (0..100).collect::<Vec<_>>());
    Ok(())
}

#[tokio::test]
async fn empty_and_gap() -> Result<()> {
    assert!(batch(vec![]).await?.is_empty());
    for (ids, why) in [(vec![0, 2], "缺少序号"), (vec![0, 0], "重复序号")] {
        let e = timeout(Duration::from_secs(2), batch(ids))
            .await?
            .unwrap_err();
        assert!(format!("{e:#}").contains(why));
    }
    Ok(())
}

#[tokio::test]
async fn routes() -> Result<()> {
    for ty in ["Demux", "Bcast"] {
        let mut graph = Builder::new()
            .template(ROUTE.replace("Demux", ty))
            .build()?;
        let tx = graph.input("in").unwrap();
        let a = graph.output("a").unwrap();
        let b = graph.output("b").unwrap();
        let task = graph.start();
        let mut msg = Envelope::new(42_u32);
        msg.info_mut().to_addr = Some(1);
        tx.send(msg).await?;
        tx.close();
        timeout(Duration::from_secs(2), task).await???;
        assert_eq!(a.recv_any().await.is_some(), ty == "Bcast");
        assert_eq!(*b.recv::<u32>().await?.unwrap().msg, 42);
    }
    Ok(())
}

#[tokio::test]
async fn merge() -> Result<()> {
    let text = r#"main="g"
[[graphs]]
name="g"
nodes=[{name="a",ty="Transport"},{name="b",ty="Transport"}]
inputs=[{name="in",cap=1,ports=["a:inp","b:inp"]}]
outputs=[{name="out",cap=1,ports=["a:out","b:out"]}]"#;
    let mut g = Builder::new().template(text).build()?;
    let tx = g.input("in").unwrap();
    let rx = g.output("out").unwrap();
    let handle = g.start();
    tx.send(Envelope::new(7_i32)).await?;
    tx.close();
    for _ in 0..2 {
        assert_eq!(*rx.recv::<i32>().await?.unwrap().msg, 7);
    }
    assert!(rx.recv_any().await.is_none());
    handle.await??;
    Ok(())
}
