struct Processor {
    data: String,
}

impl Processor {
    // self заимствуется неизменяемо
    fn analyze(&self) -> usize {
        self.data.len()
    }
    
    // self заимствуется изменяемо
    fn modify(&mut self, new_data: &str) {
        self.data.push_str(new_data);
    }
}

fn main() {
    let mut processor = Processor { data: String::from("Исходные данные") };
    
    let analysis = processor.analyze(); // Неизменяемое заимствование
    println!("Анализ: {}", analysis);
    
    processor.modify(" + добавка"); // Изменяемое заимствование
    println!("После изменения: {}", processor.data);
}
