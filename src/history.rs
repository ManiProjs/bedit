#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Edit {
    Insert { x: usize, y: usize, text: String },

    Delete { x: usize, y: usize, text: String },
}
