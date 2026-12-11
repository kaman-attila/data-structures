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
        self.data.push(item);
        
        if self.len() > 1 {
            self.sift_up(self.len() - 1);
        }
    }

    fn pop(&mut self) -> Option<T> {
        if self.len() > 2 {
            self.data.swap(0, self.len() - 1);

            let item = self.data.pop();

            self.sift_down(0);

            return item;
        }

        None
    }

    fn sift_up(&mut self, index: usize) {
        if self.data[index] > self.data[(index - 1) / 2] {
            self.data.swap(index, (index - 1) / 2);
            self.sift_up((index - 1) / 2);
        }
    }

    fn sift_down(&mut self, index: usize) {
        if self.data[index] > self.data[2 * index + 1] {
            self.data.swap(index, 2 * index + 1);
            self.sift_up(2 * index + 1);
        }
    }
}

fn main() {
    println!("Hello, world!");
}
