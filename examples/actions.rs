trait Step {
    fn process(&mut self, input: u64) -> u64;
}

struct Add(u64);

impl Step for Add {
    fn process(&mut self, input: u64) -> u64 {
        input + self.0
    }
}

struct Total {
    sum: u64,
}

impl Step for Total {
    fn process(&mut self, input: u64) -> u64 {
        self.sum += input;
        self.sum
    }
}

fn main() {
    let mut steps: Vec<Box<dyn Step>> = vec![Box::new(Add(1)), Box::new(Total { sum: 0 })];
    for n in [2, 4, 6] {
        let mut value = n;
        for step in &mut steps {
            value = step.process(value);
        }
        println!("{n} → {value}");
    }
}
