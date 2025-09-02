pub struct BinarySearchTree<T> {
    root: Option<Box<Node<T>>>,
    size: usize,
}

struct Node<T> {
    value: T,
    left: Option<Box<Node<T>>>,
    right: Option<Box<Node<T>>>,
}

impl<T: Clone + PartialEq + PartialOrd> BinarySearchTree<T> {
    pub fn new() -> Self {
        Self {
            root: None,
            size: 0,
        }
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn insert(&mut self, value: &T) {
        self.size += 1;

        if let None = self.root {
            self.root = Some(Box::new(Node {
                value: value.clone(),
                left: None,
                right: None,
            }));
            return;
        }

        let mut current = self.root.as_mut().unwrap();
        loop {
            if *value < current.value {
                if let None = current.left {
                    current.left = Some(Box::new(Node {
                        value: value.clone(),
                        left: None,
                        right: None,
                    }));
                    break;
                }
                current = current.left.as_mut().unwrap();
            } else {
                if let None = current.right {
                    current.right = Some(Box::new(Node {
                        value: value.clone(),
                        left: None,
                        right: None,
                    }));
                    break;
                }
                current = current.right.as_mut().unwrap();
            }
        }
    }

    pub fn contains(&self, value: &T) -> bool {
        let mut current = &self.root;
        while current.is_some() {
            let node = current.as_ref().unwrap();
            if *value == node.value {
                return true;
            }
            if *value < node.value {
                current = &node.left;
            } else {
                current = &node.right;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    #[test]
    fn test_random_data() {
        const NUM_VALUES: usize = 1000;
        const MIN_VALUE: i32 = -100;
        const MAX_VALUE: i32 = 100;

        let mut rng = StdRng::seed_from_u64(42);
        let values: Vec<i32> = (0..NUM_VALUES)
            .map(|_| rng.random_range(MIN_VALUE..=MAX_VALUE))
            .collect();

        let mut bst = BinarySearchTree::new();
        for (i, v) in values.iter().enumerate() {
            bst.insert(v);
            assert_eq!(bst.size(), i + 1);
        }
        for v in &values {
            assert!(bst.contains(v));
        }

        let missing_value = *values.iter().max().unwrap() + 1;
        assert!(!bst.contains(&missing_value));
    }

    #[test]
    fn test_insert_contain() {
        let values = vec![5, 1, 5, 7, 1, -2, 3];

        let mut bst = BinarySearchTree::new();
        for v in &values {
            bst.insert(v);
        }
        for v in &values {
            assert!(bst.contains(v));
        }

        let missing_value = *values.iter().max().unwrap() + 1;
        assert!(!bst.contains(&missing_value));
    }

    #[test]
    fn test_size() {
        let values = vec![5, 1, 5, 7, 1, -2, 3];

        let mut bst = BinarySearchTree::new();
        assert_eq!(bst.size(), 0);

        for (i, v) in values.iter().enumerate() {
            bst.insert(v);
            assert_eq!(bst.size(), i + 1);
        }
    }
}
