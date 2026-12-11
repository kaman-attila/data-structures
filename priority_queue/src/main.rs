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
        let mut i = self.len();
        self.data.push(item);

        while self.data[i] > self.data[(i - 1) / 2] {
            self.sift_up(i);

            i = (i - 1) / 2;
        }
    }

    fn pop(&mut self) -> Option<T> {
        if self.len() > 2 {
            self.data.swap(0, self.len() - 1);

            let item = self.data.pop();

            let mut i = 0;
            while self.data[i] > self.data[2 * i + 1] {
                self.sift_up(i);

                i = 2 * i + 1;
            }
        }

        None
    }

    fn sift_up(&mut self, index: usize) {
        self.data.swap(index, (index - 1) / 2);
    }

    fn sift_down(&mut self, index: usize) {
        self.data.swap(index, 2 * index + 1);
    }
}

fn main() {
    println!("Hello, world!");
}
