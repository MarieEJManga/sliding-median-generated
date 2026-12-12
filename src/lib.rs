use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};

// --------------------------------------------------
// Algorithm 1: Two Binary Heaps with Lazy Deletion
// --------------------------------------------------

struct DualHeap {
    lower: BinaryHeap<i64>,
    upper: BinaryHeap<Reverse<i64>>,
    delayed: HashMap<i64, usize>,
    lower_size: usize,
    upper_size: usize,
}

impl DualHeap {
    fn new() -> Self {
        Self {
            lower: BinaryHeap::new(),
            upper: BinaryHeap::new(),
            delayed: HashMap::new(),
            lower_size: 0,
            upper_size: 0,
        }
    }

    fn prune_lower(&mut self) {
        while let Some(&value) = self.lower.peek() {
            let count = self.delayed.get(&value).copied().unwrap_or(0);

            if count == 0 {
                break;
            }

            self.lower.pop();

            if count == 1 {
                self.delayed.remove(&value);
            } else {
                self.delayed.insert(value, count - 1);
            }
        }
    }

    fn prune_upper(&mut self) {
        while let Some(&Reverse(value)) = self.upper.peek() {
            let count = self.delayed.get(&value).copied().unwrap_or(0);

            if count == 0 {
                break;
            }

            self.upper.pop();

            if count == 1 {
                self.delayed.remove(&value);
            } else {
                self.delayed.insert(value, count - 1);
            }
        }
    }

    fn rebalance(&mut self) {
        self.prune_lower();
        self.prune_upper();

        while self.lower_size > self.upper_size + 1 {
            let value = self.lower.pop().unwrap();
            self.lower_size -= 1;
            self.upper.push(Reverse(value));
            self.upper_size += 1;
            self.prune_lower();
        }

        while self.lower_size < self.upper_size {
            let Reverse(value) = self.upper.pop().unwrap();
            self.upper_size -= 1;
            self.lower.push(value);
            self.lower_size += 1;
            self.prune_upper();
        }

        self.prune_lower();
        self.prune_upper();
    }

    fn add(&mut self, value: i64) {
        self.prune_lower();

        if self.lower.peek().map_or(true, |&top| value <= top) {
            self.lower.push(value);
            self.lower_size += 1;
        } else {
            self.upper.push(Reverse(value));
            self.upper_size += 1;
        }

        self.rebalance();
    }

    fn remove(&mut self, value: i64) {
        self.prune_lower();
        self.prune_upper();

        *self.delayed.entry(value).or_insert(0) += 1;

        if value <= *self.lower.peek().unwrap() {
            self.lower_size -= 1;

            if value == *self.lower.peek().unwrap() {
                self.prune_lower();
            }
        } else {
            self.upper_size -= 1;

            if self.upper.peek().map(|x| x.0) == Some(value) {
                self.prune_upper();
            }
        }

        self.rebalance();
    }

    fn median(&mut self) -> i64 {
        self.prune_lower();
        *self.lower.peek().unwrap()
    }
}

pub fn sliding_median_heaps(numbers: &[i64], k: usize) -> Vec<i64> {
    if k == 0 || k > numbers.len() {
        return Vec::new();
    }

    let mut heaps = DualHeap::new();

    for &value in &numbers[..k] {
        heaps.add(value);
    }

    let mut result = Vec::with_capacity(numbers.len() - k + 1);
    result.push(heaps.median());

    for i in k..numbers.len() {
        heaps.remove(numbers[i - k]);
        heaps.add(numbers[i]);
        result.push(heaps.median());
    }

    result
}

// --------------------------------------------------
// Algorithm 2: Two Balanced BTreeMaps
// --------------------------------------------------

fn insert_count(map: &mut BTreeMap<i64, usize>, value: i64) {
    *map.entry(value).or_insert(0) += 1;
}

fn remove_count(map: &mut BTreeMap<i64, usize>, value: i64) {
    if let Some(count) = map.get_mut(&value) {
        if *count == 1 {
            map.remove(&value);
        } else {
            *count -= 1;
        }
    }
}

fn rebalance_maps(
    lower: &mut BTreeMap<i64, usize>,
    upper: &mut BTreeMap<i64, usize>,
    lower_size: &mut usize,
    upper_size: &mut usize,
    target: usize,
) {
    while *lower_size > target {
        let value = *lower.last_key_value().unwrap().0;
        remove_count(lower, value);
        insert_count(upper, value);
        *lower_size -= 1;
        *upper_size += 1;
    }

    while *lower_size < target {
        let value = *upper.first_key_value().unwrap().0;
        remove_count(upper, value);
        insert_count(lower, value);
        *upper_size -= 1;
        *lower_size += 1;
    }
}

pub fn sliding_median_btree(numbers: &[i64], k: usize) -> Vec<i64> {
    if k == 0 || k > numbers.len() {
        return Vec::new();
    }

    let mut lower = BTreeMap::new();
    let mut upper = BTreeMap::new();

    let mut lower_size = 0;
    let mut upper_size = 0;

    // Build the first window.
    for &value in &numbers[..k] {
        if lower
            .last_key_value()
            .map_or(true, |(&largest, _)| value <= largest)
        {
            insert_count(&mut lower, value);
            lower_size += 1;
        } else {
            insert_count(&mut upper, value);
            upper_size += 1;
        }

        let target = (lower_size + upper_size + 1) / 2;

        rebalance_maps(
            &mut lower,
            &mut upper,
            &mut lower_size,
            &mut upper_size,
            target,
        );
    }

    let mut result = Vec::with_capacity(numbers.len() - k + 1);
    result.push(*lower.last_key_value().unwrap().0);

    // Slide the window.
    for i in k..numbers.len() {
        let outgoing = numbers[i - k];

        if lower.contains_key(&outgoing) {
            remove_count(&mut lower, outgoing);
            lower_size -= 1;
        } else {
            remove_count(&mut upper, outgoing);
            upper_size -= 1;
        }

        let target = (lower_size + upper_size + 1) / 2;

        rebalance_maps(
            &mut lower,
            &mut upper,
            &mut lower_size,
            &mut upper_size,
            target,
        );

        let incoming = numbers[i];

        if lower
            .last_key_value()
            .map_or(true, |(&largest, _)| incoming <= largest)
        {
            insert_count(&mut lower, incoming);
            lower_size += 1;
        } else {
            insert_count(&mut upper, incoming);
            upper_size += 1;
        }

        let target = (lower_size + upper_size + 1) / 2;

        rebalance_maps(
            &mut lower,
            &mut upper,
            &mut lower_size,
            &mut upper_size,
            target,
        );

        result.push(*lower.last_key_value().unwrap().0);
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_btree_all_equal() {
        let numbers = vec![1, 1, 1, 1, 1];
        assert_eq!(sliding_median_btree(&numbers, 1), vec![1, 1, 1, 1, 1]);
    }

    #[test]
    fn test_btree_even_window() {
        let numbers = vec![1, 3, 2, 4, 5];
        assert_eq!(sliding_median_btree(&numbers, 4), vec![2, 3]);
    }

    #[test]
    fn test_btree_full_window() {
        let numbers = vec![5, 2, 8, 1, 3];
        assert_eq!(sliding_median_btree(&numbers, 5), vec![3]);
    }

    #[test]
    fn test_btree_duplicates() {
        let numbers = vec![1, 2, 2, 2, 3, 3];
        assert_eq!(sliding_median_btree(&numbers, 3), vec![2, 2, 2, 3]);
    }

    #[test]
    fn test_both_algorithms_agree() {
        let numbers = vec![8, 2, 5, 1, 9, 3, 7, 4, 6];

        for k in 1..=numbers.len() {
            assert_eq!(
                sliding_median_heaps(&numbers, k),
                sliding_median_btree(&numbers, k)
            );
        }
    }
}
