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

        self.sift_up(self.len() - 1);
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

    fn sift_up(&mut self, mut index: usize) {
        while index > 0 {
            let parent = (index - 1) / 2;
            if self.data[index] <= self.data[parent] {
                return;
            }
            self.data.swap(index, parent);
            index = parent;
        }
    }

    fn sift_down(&mut self, mut index: usize) {
        let n = self.len();

        loop {
            let left = 2 * index + 1;
            let right = 2 * index + 2;
            let mut largest = index;

            if left < n && self.data[left] > self.data[largest] {
                largest = left;
            }

            if right < n && self.data[right] > self.data[largest] {
                largest = right;
            }

            if largest == index {
                return;
            }

            self.data.swap(index, largest);
            index = largest;
        }
    }
}

#[derive(Eq, PartialEq)]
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

impl PartialOrd for Patient {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Patient {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.urgency
            .cmp(&other.urgency)
            .then(other.arrival.cmp(&self.arrival))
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

    for (name, urgency) in [("Eszter", 1), ("Feri", 4)] {
        arrival += 1;
        room.push(Patient {
            name: name.to_string(),
            urgency,
            arrival,
        });
    }

    println!("Waiting: {}", room.len());
    while let Some(patient) = room.pop() {
        println!("Treated: {}", patient);
    }
}
