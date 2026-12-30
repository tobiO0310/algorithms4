use std::cmp::Ordering;

use rand::prelude::*;

use super::insertion_sort_x;

/// Holds different quicksort implementations
pub struct QuickSort;

fn partition<T: Ord>(arr: &mut [T], lo: usize, hi: usize) -> usize {
    let mut i = lo;
    let mut j = hi + 1;
    loop {
        loop {
            i += 1;
            if i == hi || arr[i] >= arr[lo] {
                break;
            }
        }
        loop {
            j -= 1;
            if j == lo || arr[lo] >= arr[j] {
                break;
            }
        }
        if i >= j {
            break;
        }
        arr.swap(i, j);
    }
    arr.swap(lo, j);

    j
}

fn sort<T: Ord>(arr: &mut [T], lo: usize, hi: usize) {
    if hi <= lo {
        return;
    }
    let j = partition(arr, lo, hi);
    sort(arr, lo, j.saturating_sub(1));
    sort(arr, j + 1, hi);
    debug_assert!(arr[lo..=hi].is_sorted());
}

/// see diagram on page 298 in chapter 2.3 of the book, or their website
fn three_way_sort<T: Ord>(arr: &mut [T], lo: usize, hi: usize) {
    if hi <= lo {
        return;
    }

    let mut lt = lo;
    let mut gt = hi;
    let mut i = lo + 1;

    while i <= gt {
        match arr[i].cmp(&arr[lt]) {
            Ordering::Less => {
                arr.swap(lt, i);
                lt += 1;
                i += 1;
            }
            Ordering::Greater => {
                arr.swap(i, gt);
                gt -= 1;
            }
            Ordering::Equal => {
                i += 1;
            }
        }
    }

    three_way_sort(arr, lo, lt.saturating_sub(1));
    three_way_sort(arr, gt + 1, hi);
    debug_assert!(arr[lo..=hi].is_sorted());
}

fn median3<T: Ord>(arr: &mut [T], i: usize, j: usize, k: usize) -> usize {
    if arr[i] < arr[j] {
        // i < j
        if arr[j] < arr[k] {
            // i < j < k -> j is median
            j
        } else if arr[i] < arr[k] {
            // i < k <= j -> k is median
            k
        } else {
            // k <= i < j -> i is median
            i
        }
    } else {
        // j <= i
        if arr[k] < arr[j] {
            // k < j <= i -> j is median
            j
        } else if arr[k] < arr[i] {
            // j <= k < i -> k is median
            k
        } else {
            // j <= i <= k -> i is median
            i
        }
    }
}

const INSERTION_SORT_CUTOFF: u8 = 8;
const MEDIAN_OF_3_CUTOFF: u8 = 40;

/// Sort the array using some heuristics for optimized sorting
///
/// This function has been implemented slightly differently from the book
/// it uses some pivoting and slightly different math to allow for ZSTs,
/// which are not apart of Java but apart of Rust.
fn optimized_sort<T: Ord>(arr: &mut [T]) {
    let n = arr.len();

    // cutoff to insertion sort  :3
    if n <= INSERTION_SORT_CUTOFF as usize {
        insertion_sort_x(arr);
        return;
    }

    let hi = n - 1;

    // use the median-of-3 as partitioning element :)
    if n <= MEDIAN_OF_3_CUTOFF as usize {
        let m = median3(arr, 0, n / 2, hi);
        arr.swap(m, 0);
    }
    // use the Tukey ninther as partitioning element
    else {
        let eps = n / 8;
        let mid = n / 2;
        let m1 = median3(arr, 0, eps, 2 * eps);
        let m2 = median3(arr, mid - eps, mid, mid + eps);
        let m3 = median3(arr, hi - 2 * eps, hi - eps, hi);
        let ninther = median3(arr, m1, m2, m3);
        arr.swap(ninther, 0);
    }

    // Bentley-McIlroy 3-way partitioning
    let (mut i, mut j) = (0, hi);
    let (mut p, mut right_pivots) = (0, 0usize);

    loop {
        loop {
            i += 1;
            if arr[i] >= arr[0] || i == hi {
                break;
            }
        }
        loop {
            if arr[0] >= arr[j] || j == 0 {
                break;
            }
            j -= 1;
        }

        // pointers cross
        if i == j && arr[i] == arr[0] {
            p += 1;
            arr.swap(p, i);
        }
        if i >= j {
            break;
        }

        arr.swap(i, j);
        if arr[i] == arr[0] {
            p += 1;
            arr.swap(p, i);
        }
        if arr[j] == arr[0] {
            arr.swap(hi - right_pivots, j);
            right_pivots += 1;
        }
        j -= 1; // ensure j isn't stuck on a newly swapped pivot
    }

    // Move equal elements from both ends to the center
    // Left partition becomes `0..left_end` & right partition becomes `right_start..n`
    let mut right_start = j + 1;
    for k in 0..=p {
        arr.swap(k, j);
        j = j.saturating_sub(1);
    }
    for offset in 0..right_pivots {
        arr.swap(hi - offset, right_start);
        right_start += 1;
    }

    // `j` points to the last element < pivot
    // unless all elements >= pivot, where `j == 0` and `arr[0] == pivot`
    let left_end = if arr[j] < arr[right_start - 1] {
        j + 1
    } else {
        0
    };

    optimized_sort(&mut arr[..left_end]);
    optimized_sort(&mut arr[right_start..]);
    debug_assert!(arr.is_sorted())
}

impl QuickSort {
    /// Sorts the array in-place using quicksort
    ///
    /// In the worst case, this makes ~ 2*n* ln *n* compares on average—and
    /// &frac16; that many exchanges—to sort any array of length *n* with distinct keys.
    ///
    /// It is stable and uses &Theta;(1) extra space (not including input array).
    pub fn sort<T: Ord>(arr: &mut [T]) {
        let mut rand = rand::rng();
        arr.shuffle(&mut rand);
        sort(arr, 0, arr.len() - 1);
        debug_assert!(arr.is_sorted())
    }

    /// Sorts the array in-place using three-way quicksort
    ///
    /// This implementation makes ~ (2ln 2) *N H* compares on an array of length *N*,
    /// where *H* is the Shannon entropy, defined by the frequencies of the key values.
    /// In the worst case *H* is equal to lg *N*, and this happens when all keys are distinct.
    ///
    /// It is stable and uses &Theta;(1) extra space (not including input array).
    pub fn three_way_sort<T: Ord>(arr: &mut [T]) {
        let mut rand = rand::rng();
        arr.shuffle(&mut rand);
        three_way_sort(arr, 0, arr.len() - 1);
        debug_assert!(arr.is_sorted());
    }

    /// Sorts the array in-place using an optimized version of quick sort with
    /// Bentley-McIlroy 3-way partitioning, Tukey's ninther, and a cutoff to insertion sort.
    ///
    /// It is stable and uses &Theta;(1) extra space (not including input array).
    pub fn optimized<T: Ord>(arr: &mut [T]) {
        optimized_sort(arr);
        debug_assert!(arr.is_sorted());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quick_sort<T: Ord>(arr: &mut [T]) {
        QuickSort::sort(arr)
    }

    fn three_way_quick_sort<T: Ord>(arr: &mut [T]) {
        QuickSort::three_way_sort(arr)
    }

    fn optimized_quick_sort<T: Ord>(arr: &mut [T]) {
        QuickSort::optimized(arr);
    }

    test_sort!(quick_sort, three_way_quick_sort, optimized_quick_sort);
    test_sort!(noalloc quick_sort, three_way_quick_sort, optimized_quick_sort);
}
