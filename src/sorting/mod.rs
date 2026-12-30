//! This module holds all the different sorting algorithms described in chapter 2 of the book.
//!
//! ## Examples
//!
//! Sort an array :)
//! ```
//! use algorithms4::MergeSort;
//!
//! let mut vec = vec![4, 1, 8, 10, 47, 2];
//! # let mut og_sorted_vec = vec.clone();
//! # og_sorted_vec.sort();
//! MergeSort::bottom_up_sort(&mut vec);
//! # assert_eq!(vec, og_sorted_vec);
//! ```

#[cfg(test)]
macro_rules! test_sort {
    ($($name:ident),*) => ($(
        pastey::paste! {
            #[test]
            fn [<$name _works>]() {
                let mut arr = vec![4, 5, 2, 6, 3, 1];
                $name(&mut arr);
                assert!(arr.is_sorted());
                assert_eq!(arr, vec![1, 2, 3, 4, 5, 6]);
            }

            #[test]
            fn [<$name _big_works>]() {
                let mut rand = rand::rng();

                let mut arr = vec![0; 100];
                for item in arr.iter_mut() {
                    *item = rand.random_range(0..1000);
                }

                let mut clone = arr.clone();
                clone.sort(); // assume rust's sorting works

                $name(&mut arr);

                assert!(arr.is_sorted());
                assert_eq!(arr, clone);
            }

            #[test]
            fn [<$name _really_big_works>]() {
                let mut rand = rand::rng();

                let mut arr = vec![0; 10_000];
                for item in arr.iter_mut() {
                    *item = rand.random_range(0..1000);
                }

                let mut clone = arr.clone();
                clone.sort(); // assume rust's sorting works

                $name(&mut arr);

                assert!(arr.is_sorted());
                assert_eq!(arr, clone);
            }

            #[test]
            fn [<$name _single>]() {
                let mut arr = vec![1];
                $name(&mut arr);
                assert!(arr.is_sorted());
                assert_eq!(arr, vec![1]);
            }

            #[test]
            fn [<$name _pre_sorted>]() {
                let mut arr = vec![1, 4, 5, 9, 14, 42];
                $name(&mut arr);
                assert!(arr.is_sorted());
                assert_eq!(arr, vec![1, 4, 5, 9, 14, 42]);
            }

            #[test]
            fn [<$name _str_works>]() {
                let mut rand = rand::rng();

                let mut arr = crate::strings::RANDOM_STRINGS_FOR_TESTING.to_owned();
                arr.shuffle(&mut rand);

                $name(&mut arr);
                assert!(arr.is_sorted());
            }

            #[test]
            fn [<$name _really_big_boxes_works>]() {
                let mut rand = rand::rng();

                let mut arr = Vec::with_capacity(10_000);
                for _ in 0..arr.capacity() {
                    arr.push(Box::new(rand.random_range(0..1000)));
                }

                let mut clone = arr.to_vec();
                clone.sort(); // assume rust's sorting works

                $name(&mut arr);

                assert!(arr.is_sorted());
                assert_eq!(arr, clone);
            }

            #[test]
            #[should_panic]
            fn [<$name _should_panic>]() { // test for Miri's UB tester (panic unwrapping drops values correctly)
                let mut rand = rand::rng();

                #[derive(Debug, Clone)]
                struct PanicsOrd(u64);
                impl PartialEq for PanicsOrd {
                    fn eq(&self, other: &Self) -> bool {
                        self.0 == other.0
                    }
                }
                impl Eq for PanicsOrd {}
                impl PartialOrd for PanicsOrd {
                    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                        Some(self.cmp(other))
                    }
                }
                impl Ord for PanicsOrd {
                    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                        assert!(self.0 <= 100);

                        self.0.cmp(&other.0)
                    }
                }

                let mut arr = Vec::with_capacity(100);
                for _ in 0..arr.capacity() {
                    arr.push(PanicsOrd(rand.random_range(0..1000)));
                }

                let mut clone = arr.clone();
                clone.sort(); // assume rust's sorting works

                $name(&mut arr);

                assert!(arr.is_sorted());
                assert_eq!(arr, clone);
            }
        }
    )*);
    (noalloc $($name:ident),*) => ($(
        pastey::paste! {
            #[test]
            fn [<$name _no_alloc_works>]() {
                let mut arr = [4, 5, 2, 6, 3, 1];
                $name(&mut arr);
                assert!(arr.is_sorted());
                assert_eq!(arr, [1, 2, 3, 4, 5, 6]);
            }

            #[test]
            fn [<$name _no_alloc_big_works>]() {
                let mut rand = rand::rng();

                let mut arr = [0; 100];
                for item in arr.iter_mut() {
                    *item = rand.random_range(0..1000);
                }

                let mut clone = arr; // copy
                clone.sort(); // assume rust's sorting works

                $name(&mut arr);

                assert!(arr.is_sorted());
                assert_eq!(arr, clone);
            }

            #[test]
            fn [<$name _no_alloc_really_big_works>]() {
                let mut rand = rand::rng();

                let mut arr = [0; 10_000];
                for item in arr.iter_mut() {
                    *item = rand.random_range(0..1000);
                }

                let mut clone = arr; // copy
                clone.sort(); // assume rust's sorting works

                $name(&mut arr);

                assert!(arr.is_sorted());
                assert_eq!(arr, clone);
            }
        }
    )*);
}

mod elementary;
mod merge;
pub mod priority_queue;
mod quick;

pub use elementary::*;
pub use merge::MergeSort;
pub use priority_queue::{
    HeapSort, IndexPriorityQueue, IndexPriorityQueueErrors, PriorityQueue,
};
pub use quick::QuickSort;
