use std::collections::HashSet;
use std::hash::Hash;

pub trait CollectionExtension<T> {
    fn deduplicate(&self) -> Self;
    fn intersect(&self, other: &Self) -> Self;
    fn except(&self, item: &T) -> Self;
    fn prepend_item(&self, item: &T) -> Self;
    fn append_item(&self, item: &T) -> Self;
    fn push_all(&mut self, other: &Self);
    fn map<U, F>(&self, mapper: F) -> Vec<U>
    where
        F: Fn(&T) -> U;
}

impl<T> CollectionExtension<T> for Vec<T>
where
    T: Clone + Eq,
{
    fn deduplicate(&self) -> Self {
        let mut result = vec![];
        for item in self {
            if !result.contains(item) {
                result.push(item.clone())
            }
        }
        result
    }

    fn intersect(&self, other: &Self) -> Self {
        self.iter()
            .filter(|&v| other.contains(v))
            .cloned()
            .collect()
    }

    fn except(&self, item: &T) -> Self {
        self.iter().filter(|&v| v.ne(item)).cloned().collect()
    }

    fn prepend_item(&self, item: &T) -> Self {
        vec![item.clone()].into_iter().chain(self.clone()).collect()
    }

    fn append_item(&self, item: &T) -> Self {
        self.iter().cloned().chain(vec![item.clone()]).collect()
    }

    fn push_all(&mut self, other: &Self) {
        for value in other {
            self.push(value.clone());
        }
    }

    fn map<U, F>(&self, mapper: F) -> Vec<U>
    where
        F: Fn(&T) -> U,
    {
        self.iter().map(mapper).collect()
    }
}

impl<T> CollectionExtension<T> for HashSet<T>
where
    T: Clone + Eq + Hash,
{
    fn deduplicate(&self) -> Self {
        self.clone() // set is unique by default
    }

    fn intersect(&self, other: &Self) -> Self {
        self.iter()
            .filter(|&v| other.contains(v))
            .cloned()
            .collect()
    }

    fn except(&self, item: &T) -> Self {
        self.iter().filter(|&v| v.ne(item)).cloned().collect()
    }

    fn prepend_item(&self, item: &T) -> Self {
        vec![item.clone()].into_iter().chain(self.clone()).collect()
    }

    fn append_item(&self, item: &T) -> Self {
        self.iter().cloned().chain(vec![item.clone()]).collect()
    }

    fn push_all(&mut self, other: &Self) {
        for value in other {
            self.insert(value.clone());
        }
    }

    fn map<U, F>(&self, mapper: F) -> Vec<U>
    where
        F: Fn(&T) -> U,
    {
        self.iter().map(mapper).collect()
    }
}

pub trait VecToString {
    fn to_string(&self) -> Vec<String>;
}

impl<T> VecToString for Vec<T>
where
    T: ToString,
{
    fn to_string(&self) -> Vec<String> {
        self.iter().map(|s| s.to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::util::collection::{CollectionExtension, VecToString};
    use std::collections::HashSet;

    fn set(values: &[i32]) -> HashSet<i32> {
        values.iter().copied().collect()
    }

    #[test]
    fn test_vec_deduplicate_keeps_first_occurrence_order() {
        assert_eq!(vec![3, 1, 3, 2, 1, 4].deduplicate(), vec![3, 1, 2, 4]);
        assert!(Vec::<i32>::new().deduplicate().is_empty());
    }

    #[test]
    fn test_vec_intersect() {
        assert_eq!(vec![1, 2, 3, 4, 2].intersect(&vec![2, 4, 6]), vec![2, 4, 2]);
        assert!(vec![1, 2].intersect(&vec![3, 4]).is_empty());
    }

    #[test]
    fn test_vec_except_removes_all_occurrences() {
        assert_eq!(vec![1, 2, 1, 3].except(&1), vec![2, 3]);
        assert_eq!(vec![1, 2, 3].except(&5), vec![1, 2, 3]);
    }

    #[test]
    fn test_vec_prepend_and_append_item() {
        let v = vec![2, 3];
        assert_eq!(v.prepend_item(&1), vec![1, 2, 3]);
        assert_eq!(v.append_item(&4), vec![2, 3, 4]);
        // Original is untouched
        assert_eq!(v, vec![2, 3]);
    }

    #[test]
    fn test_vec_push_all() {
        let mut v = vec![1, 2];
        v.push_all(&vec![2, 3]);
        assert_eq!(v, vec![1, 2, 2, 3]);
    }

    #[test]
    fn test_vec_map() {
        assert_eq!(vec![1, 2, 3].map(|v| v * 10), vec![10, 20, 30]);
        assert_eq!(vec!["a", "bc"].map(|s| s.len()), vec![1, 2]);
    }

    #[test]
    fn test_set_deduplicate() {
        assert_eq!(set(&[1, 2, 3]).deduplicate(), set(&[1, 2, 3]));
    }

    #[test]
    fn test_set_intersect() {
        assert_eq!(set(&[1, 2, 3, 4]).intersect(&set(&[2, 4, 6])), set(&[2, 4]));
        assert_eq!(set(&[1, 2]).intersect(&set(&[3])), set(&[]));
    }

    #[test]
    fn test_set_except() {
        assert_eq!(set(&[1, 2, 3]).except(&2), set(&[1, 3]));
        assert_eq!(set(&[1, 2, 3]).except(&5), set(&[1, 2, 3]));
    }

    #[test]
    fn test_set_prepend_and_append_item() {
        let s = set(&[1, 2]);
        assert_eq!(s.prepend_item(&3), set(&[1, 2, 3]));
        assert_eq!(s.append_item(&3), set(&[1, 2, 3]));
        assert_eq!(s.append_item(&1), set(&[1, 2]));
    }

    #[test]
    fn test_set_push_all() {
        let mut s = set(&[1, 2]);
        s.push_all(&set(&[2, 3]));
        assert_eq!(s, set(&[1, 2, 3]));
    }

    #[test]
    fn test_set_map() {
        let mut result = set(&[1, 2, 3]).map(|v| v * 2);
        result.sort();
        assert_eq!(result, vec![2, 4, 6]);
    }

    #[test]
    fn test_vec_to_string() {
        assert_eq!(vec![1, 22, -3].to_string(), vec!["1", "22", "-3"]);
        assert_eq!(vec!['a', 'b'].to_string(), vec!["a", "b"]);
    }
}
