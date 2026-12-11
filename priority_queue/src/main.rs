struct PriorityQueue<T> {
    data: Vec<T>,
}

impl<T: Ord> PriorityQueue<T> {
    fn new() -> Self {
        PriorityQueue { data: vec![] }
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    fn push(&mut self, item: T)
    fn pop(&mut self) -> Option<T>

    fn sift_up(&mut self, index: usize)
    fn sift_down(&mut self, index: usize)
}

fn main() {
    println!("Hello, world!");
}
