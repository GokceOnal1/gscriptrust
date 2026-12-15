#[derive(Default)]
pub struct ValuePool {
    value_vec: Vec<f32>
}

impl ValuePool {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn write_value(&mut self, v: f32) {
        self.value_vec.push(v);
    }
    pub fn top_index(&self) -> Option<u8> {
        u8::try_from(self.value_vec.len() - 1).ok()
    }
    pub fn print_value_at(&self, i: usize) {
        print!("'{}'", self.value_vec.get(i).unwrap());
    }
    pub fn value_at(&self, i: usize) -> f32 {
        *self.value_vec.get(i).unwrap()
    }
}