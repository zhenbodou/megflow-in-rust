use mini_flow::Envelope;

fn main() -> anyhow::Result<()> {
    let mut frame = Envelope::new(vec![20_u8, 40]);
    frame.info_mut().partial_id = Some(0);
    let sealed = frame.seal();
    let mut copy = sealed.clone();
    copy.info_mut().tag = Some("归档".into());
    assert!(sealed.info().tag.is_none());
    let frame = sealed.typed::<Vec<u8>>()?;
    println!("{:?} {:?}", frame.info().partial_id, frame.msg);
    assert!(copy.typed::<String>().is_err());
    Ok(())
}
