use anyhow::{ensure, Context, Result};

fn read_pixel(text: Option<&str>) -> Result<Option<u8>> {
    let Some(word) = text else {
        return Ok(None);
    };
    let n = word.parse::<u16>().context("需要一个非负整数")?;
    ensure!(n <= 255, "像素超过 255");
    Ok(Some(n as u8))
}

fn main() {
    for input in [Some("0"), Some("30"), None, Some("abc"), Some("300")] {
        match read_pixel(input) {
            Ok(Some(n)) => println!("读到 {n}"),
            Ok(None) => println!("已结束"),
            Err(reason) => println!("失败，{reason}"),
        }
    }
}
