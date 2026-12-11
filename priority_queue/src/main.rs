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
        if !self.is_empty() {
            let n = self.len();
            self.data.swap(0, n - 1);

            let item = self.data.pop();

            if n > 1 {
                self.sift_down(0);
            }

            return item;
        }

        None
    }

    fn sift_up(&mut self, index: usize) {
        if self.data[index] > self.data[(index - 1) / 2] {
            self.data.swap(index, (index - 1) / 2);
            if (index - 1) / 2 != 0 {
                self.sift_up((index - 1) / 2);
            }
        }
    }

    fn sift_down(&mut self, index: usize) {
        if self.data[index] > self.data[2 * index + 1] {
            self.data.swap(index, 2 * index + 1);
            self.sift_up(2 * index + 1);
        }
    }
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Patient {
    name: String,
    urgency: u8,
    arrival: u32,
}

impl std::fmt::Display for Patient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} (urgency: {}, arrival: {})",
            self.name, self.urgency, self.arrival
        )
    }
}

fn main() {
    let mut room: PriorityQueue<Patient> = PriorityQueue::new();
    let mut arrival = 0;

    for (name, urgency) in [("Anna", 2), ("Bence", 5), ("Csilla", 3), ("Dani", 5)] {
        arrival += 1;
        room.push(Patient {
            name: name.to_string(),
            urgency,
            arrival,
        });
    }

    println!("Next patient: {}", room.peek().unwrap());
    println!("Treated: {}", room.pop().unwrap());
}
