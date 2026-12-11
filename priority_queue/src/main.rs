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

    fn push(&mut self, item: T) {
        let mut i = self.data.len();
        self.data.push(item);

        while self.data[i] > self.data[(i - 1) / 2] {
            self.sift_up(i);

            i = (i - 1) / 2;
        }
    }

    fn pop(&mut self) -> Option<T> {}

    fn sift_up(&mut self, index: usize) {
        self.data.swap(index, (index - 1) / 2);
    }

    fn sift_down(&mut self, index: usize) {}
}

fn main() {
    println!("Hello, world!");
}
