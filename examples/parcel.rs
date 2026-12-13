struct Parcel<T> {
    id: u64,
    data: T,
}

impl<T> Parcel<T> {
    fn new(id: u64, data: T) -> Self {
        Self { id, data }
    }

    fn number(&self) -> u64 {
        self.id
    }

    fn change<U>(self, convert: impl FnOnce(T) -> U) -> Parcel<U> {
        Parcel {
            id: self.id,
            data: convert(self.data),
        }
    }
}

fn main() {
    let frame = Parcel::new(7, [20_u8, 40]);
    println!("收到第 {} 帧", frame.number());
    let value = frame.change(|[a, b]| (u64::from(a) + u64::from(b)) / 2);
    println!("{} → {}", value.number(), value.data);
    let label = value.change(|n| if n < 100 { "偏暗" } else { "正常" });
    println!("{} → {}", label.number(), label.data);
}
