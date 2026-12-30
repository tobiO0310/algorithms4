use std::{mem, ptr};

use crate::utilities::{arithmetic_iter, geometric_iter};

/// Panic guard for [merge] function.
///
/// Ensures that memory safety is still upheld
/// even during a panic. :)))
struct MergeGuard<T> {
    arr_ptr: *mut T,
    aux_ptr: *const T,
    mid: usize,
    hi: usize,
    i: usize,
    j: usize,
    k: usize,
}

impl<T> Drop for MergeGuard<T> {
    fn drop(&mut self) {
        // `k > hi` -> the merge finished normally & `arr` is already valid.
        if self.k > self.hi {
            return;
        }

        // SAFETY: A panic occurred mid-merge. (else k > hi)
        //
        // `arr[..self.k]` contains valid merged elements, while `arr[self.k..]`
        // contains stale copies that would cause a double-free if dropped.
        // -> Overwrite remaining stale copies with the remaining unmerged elements
        // from `aux`. Thereby every original element exists in `arr` exactly once.
        unsafe {
            let left_rem = (self.mid + 1).saturating_sub(self.i);
            if left_rem > 0 {
                ptr::copy_nonoverlapping(
                    self.aux_ptr.add(self.i),
                    self.arr_ptr.add(self.k),
                    left_rem,
                );
                self.k += left_rem;
            }

            let right_rem = (self.hi + 1).saturating_sub(self.j);
            if right_rem > 0 {
                ptr::copy_nonoverlapping(
                    self.aux_ptr.add(self.j),
                    self.arr_ptr.add(self.k),
                    right_rem,
                );
            }
        }
    }
}

fn merge<T: Ord>(arr: &mut [T], aux: &mut [mem::MaybeUninit<T>], mid: usize) {
    if arr.len() <= 1 || mid >= arr.len() - 1 {
        return;
    }

    assert!(arr.len() <= aux.len());

    debug_assert!(arr[..=mid].is_sorted());
    debug_assert!(arr[(mid + 1)..].is_sorted());

    let hi = arr.len() - 1;
    let arr_ptr = arr.as_mut_ptr();
    let aux_ptr = aux.as_mut_ptr().cast::<T>();

    // SAFETY:
    // - `assert!(arr.len() <= aux.len())` guarantees `aux` has enough capacity.
    // - `arr` and `aux` are non-overlapping mutable slices.
    // - `MergeGuard` ensures `arr` always contains a valid permutation of its
    //   original elements even if `<T as Ord>::cmp` panics.
    unsafe {
        ptr::copy_nonoverlapping(arr_ptr, aux_ptr, arr.len());

        let mut guard = MergeGuard {
            arr_ptr,
            aux_ptr,
            mid,
            hi,
            i: 0,
            j: mid + 1,
            k: 0,
        };

        while guard.k <= hi {
            if guard.i > mid {
                ptr::copy_nonoverlapping(
                    aux_ptr.add(guard.j),
                    arr_ptr.add(guard.k),
                    1,
                );
                guard.j += 1;
            } else if guard.j > hi {
                ptr::copy_nonoverlapping(
                    aux_ptr.add(guard.i),
                    arr_ptr.add(guard.k),
                    1,
                );
                guard.i += 1;
            } else if *aux_ptr.add(guard.j) < *aux_ptr.add(guard.i) {
                ptr::copy_nonoverlapping(
                    aux_ptr.add(guard.j),
                    arr_ptr.add(guard.k),
                    1,
                );
                guard.j += 1;
            } else {
                ptr::copy_nonoverlapping(
                    aux_ptr.add(guard.i),
                    arr_ptr.add(guard.k),
                    1,
                );
                guard.i += 1;
            }
            guard.k += 1;
        }
        // rust should make MergeGuard a zero-cost no-op
        // since it lives on the stack and `guard.k == hi + 1`
    }

    debug_assert!(arr.is_sorted());
}

fn top_down_sort<T: Ord>(arr: &mut [T], aux: &mut [mem::MaybeUninit<T>]) {
    if arr.len() <= 1 {
        return;
    }
    let mid = (arr.len() - 1) / 2;
    top_down_sort(&mut arr[..=mid], &mut aux[..=mid]);
    top_down_sort(&mut arr[(mid + 1)..], &mut aux[(mid + 1)..]);
    merge(arr, aux, mid);
}

fn index_merge<T: Ord>(
    arr: &[T],
    index: &mut [usize],
    aux: &mut [usize],
    mid: usize,
) {
    // copy from index to aux
    aux.clone_from_slice(index);

    // merge into index
    let mut i = 0;
    let mut j = mid + 1;
    let hi = index.len() - 1;

    for item in index.iter_mut() {
        if i > mid {
            *item = aux[j];
            j += 1;
        } else if j > hi {
            *item = aux[i];
            i += 1;
        } else if arr[aux[j]] < arr[aux[i]] {
            *item = aux[j];
            j += 1;
        } else {
            *item = aux[i];
            i += 1;
        }
    }
}

fn index_sort<T: Ord>(arr: &[T], index: &mut [usize], aux: &mut [usize]) {
    if index.len() <= 1 {
        return;
    }
    let mid = (index.len() - 1) / 2;
    index_sort(arr, &mut index[..=mid], &mut aux[..=mid]);
    index_sort(arr, &mut index[(mid + 1)..], &mut aux[(mid + 1)..]);
    index_merge(arr, index, aux, mid);
}

/// Holds different merge sort implementations
pub struct MergeSort;

impl MergeSort {
    /// Sorts the array using top-down merge sort.
    ///
    /// In the worst case, this takes &Theta;(*n* log *n*) time
    /// to sort any array of length *n* (with the assumptions that comparisons take constant time)
    /// It does between ~ &frac12; *n* log<sub>2</sub> *n* and ~ *n* log<sub>2</sub> *n* compares.
    ///
    /// It is stable and uses &Theta;(*n*) extra space (not including input array).
    ///
    /// ## Notes
    ///
    /// This does use recursion, so to avoid stack overflows it is recommended
    /// to use [MergeSort::bottom_up_sort] instead, if merge sort is desired.
    pub fn top_down_sort<T: Ord>(arr: &mut [T]) {
        let mut aux = (0..arr.len())
            .map(|_| mem::MaybeUninit::zeroed())
            .collect::<Vec<_>>();
        top_down_sort(arr, &mut aux);
        debug_assert!(arr.is_sorted());
    }

    /// Sorts the array using bottom-up merge sort.
    ///
    /// In the worst case, this takes &Theta;(*n* log *n*) time
    /// to sort any array of length *n* (with the assumptions that comparisons take constant time)
    /// It does between ~ &frac12; *n* log<sub>2</sub> *n* and ~ *n* log<sub>2</sub> *n* compares.
    ///
    /// It is stable and uses &Theta;(*n*) extra space (not including input array).
    pub fn bottom_up_sort<T: Ord>(arr: &mut [T]) {
        let n = arr.len();
        let mut aux = (0..arr.len())
            .map(|_| mem::MaybeUninit::zeroed())
            .collect::<Vec<_>>();
        for len in geometric_iter(1, 2).take_while(|&len| len < n) {
            for lo in arithmetic_iter(0, 2 * len).take_while(|&lo| lo < n - len)
            {
                let mid = lo + len - 1;
                let hi = (lo + len + len - 1).min(n - 1);
                merge(&mut arr[lo..=hi], &mut aux[lo..=hi], mid - lo);
            }
        }
        debug_assert!(arr.is_sorted());
    }

    /// Returns a permutation with elements from the array in a sorted order.
    ///
    /// It has the same time and space complexity as [MergeSort::top_down_sort].
    #[must_use] // the result is the reason for calling this
    pub fn index_sort<T: Ord>(arr: &[T]) -> Vec<usize> {
        let n = arr.len();
        let mut index = (0..n).collect::<Vec<_>>();
        let mut aux = (0..n).collect::<Vec<_>>();

        debug_assert_eq!(index.len(), n);
        debug_assert_eq!(aux.len(), n);

        index_sort(arr, &mut index, &mut aux);

        index
    }
}

#[cfg(test)]
mod tests {
    use rand::prelude::*;

    use super::*;

    fn top_down_sort<T: Ord>(arr: &mut [T]) {
        MergeSort::top_down_sort(arr)
    }

    fn bottom_up_sort<T: Ord>(arr: &mut [T]) {
        MergeSort::bottom_up_sort(arr)
    }

    fn index_sort<T: Ord>(arr: &mut Vec<T>) {
        use std::{collections::BTreeSet, mem};

        let res = MergeSort::index_sort(arr);

        // drain arr, so we can extend it with
        // the sorted values later without cloning
        // 
        // use MaybeUninit to allow swapping via *mut pointers.
        let mut new_arr = arr
            .drain(..)
            .map(mem::MaybeUninit::new)
            .collect::<Vec<mem::MaybeUninit<T>>>();

        // ensure all indexes are unique (for unsafe code)
        // this should already be done from the way it creates the index vector ((0..n).collect::<Vec<_>>())
        // however, for extra safety we test here
        assert_eq!(
            res.iter().copied().collect::<BTreeSet<_>>().len(),
            res.len()
        );

        // convert the index vec into a sorted iterator of T
        // and then extend the arr with the sorted iterator
        arr.extend(res.into_iter().map::<T, _>(|i| {
            // SAFETY:
            // - All values in res are unique
            // - Both *mut v and new_arr[i] are valid pointers (since rust creates them)
            unsafe {
                let mut v = mem::MaybeUninit::zeroed();

                ptr::swap(v.as_mut_ptr(), new_arr[i].as_mut_ptr());

                v.assume_init() // v is not init, as it was swapped from new_arr to here
            }
        }))
    }

    test_sort!(top_down_sort, bottom_up_sort, index_sort);
    test_sort!(noalloc top_down_sort, bottom_up_sort);
}
