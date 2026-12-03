#![allow(dead_code, unused_variables)]

use std::collections::HashSet;
use std::hash::Hash;

// 1. Reverse each half and keep the center in place for odd lengths.
fn flap<T>(v: &Vec<T>) -> Vec<&T> {
    let middle = v.len() / 2;
    let right_start = middle + v.len() % 2;
    let mut result = Vec::with_capacity(v.len());
    result.extend(v[..middle].iter().rev());
    result.extend(&v[middle..right_start]);
    result.extend(v[right_start..].iter().rev());
    result
}

// 2. Return one borrow for each distinct value in either vector.
fn union<'a, T: Eq>(v1: &'a Vec<T>, v2: &'a Vec<T>) -> Vec<&'a T> {
    let mut result = Vec::new();
    for item in v1.iter().chain(v2) {
        if !result.contains(&item) {
            result.push(item);
        }
    }
    result
}

// 3a. Explain the diagnostic from the handout's original attempt here.
// E0502 occurs at friends.insert(...). The outer friends.iter() holds an
// immutable borrow of friends so it can keep yielding (a, b) pairs. The inner
// friends.iter() also borrows friends and must keep yielding (c, d) pairs.
// Cloning a and d produces owned strings, but both iterators still need the
// set afterward. Insertion needs a mutable borrow and could rearrange the
// set's storage while those iterators are reading it.

// 3b. Add inferred pairs until the relation is transitively closed.
fn transitive_closure(friends: &mut HashSet<(String, String)>) {
    close_transitively(friends);
}

fn close_transitively<T: Clone + Hash + Eq>(relation: &mut HashSet<(T, T)>) {
    loop {
        let pairs: HashSet<_> = relation.iter().map(|(from, to)| (from, to)).collect();
        let mut missing = HashSet::new();
        for &(from, middle) in &pairs {
            for &(next, to) in &pairs {
                if middle == next && !pairs.contains(&(from, to)) {
                    missing.insert((from, to));
                }
            }
        }
        if missing.is_empty() {
            break;
        }

        // Own the new pairs before mutating the set they were inferred from.
        let additions: Vec<_> = missing
            .into_iter()
            .map(|(from, to)| (from.clone(), to.clone()))
            .collect();
        relation.extend(additions);
    }
}

// 3c. Add reverse pairs without cloning the whole set.
fn symmetric_closure<T: Clone + Hash + Eq>(relation: &mut HashSet<(T, T)>) {
    let pairs: HashSet<_> = relation.iter().map(|(from, to)| (from, to)).collect();
    let reverse_pairs: Vec<_> = pairs
        .iter()
        .filter(|&&(from, to)| !pairs.contains(&(to, from)))
        .map(|&(from, to)| (to.clone(), from.clone()))
        .collect();
    relation.extend(reverse_pairs);
}

// 3d. Add pairs until the relation satisfies both closure properties.
fn transitive_symmetric_closure<T: Clone + Hash + Eq>(relation: &mut HashSet<(T, T)>) {
    symmetric_closure(relation);
    // Every path in a symmetric relation can also be followed in reverse.
    close_transitively(relation);
}

// 4. Move elements into permutation order in worst-case O(n) time.
fn apply_permutation<T>(mut a: Vec<T>, perm: &Vec<usize>) -> Vec<T> {
    let len = a.len();
    let mut source = Vec::with_capacity(len);
    while let Some(item) = a.pop() {
        source.push(Some(item));
    }
    source.reverse();

    let mut target = Vec::with_capacity(len);
    target.resize_with(len, || None);
    for (slot, &source_index) in target.iter_mut().zip(perm) {
        std::mem::swap(slot, &mut source[source_index]);
    }

    // Reuse the emptied input vector to hold the result.
    for slot in target {
        if let Some(item) = slot {
            a.push(item);
        }
    }
    a
}

#[cfg(test)]
mod checks {
    use super::*;

    #[test]
    fn q1_flap() {
        struct Item(char);

        for (input, expected) in [
            ("", ""),
            ("a", "a"),
            ("abcde", "baced"),
            ("abcdef", "cbafed"),
        ] {
            let values = input.chars().map(Item).collect();
            let actual: String = flap(&values).iter().map(|item| item.0).collect();
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn q2_union() {
        let v1 = vec!["ab", "cd", "ab", "xz"];
        let v2 = vec!["ef", "ab", "cd", "gh", "ef"];
        let mut actual: Vec<_> = union(&v1, &v2).into_iter().copied().collect();
        actual.sort_unstable();
        assert_eq!(actual, ["ab", "cd", "ef", "gh", "xz"]);
    }

    #[test]
    fn q3b_transitive() {
        let mut friends = HashSet::from([
            ("Nev".to_owned(), "Isa".to_owned()),
            ("Isa".to_owned(), "Haten".to_owned()),
            ("Haten".to_owned(), "Arnan".to_owned()),
            ("Isa".to_owned(), "Artyan".to_owned()),
        ]);
        let mut expected = friends.clone();
        expected.extend([
            ("Nev".to_owned(), "Haten".to_owned()),
            ("Nev".to_owned(), "Arnan".to_owned()),
            ("Nev".to_owned(), "Artyan".to_owned()),
            ("Isa".to_owned(), "Arnan".to_owned()),
        ]);
        transitive_closure(&mut friends);
        assert_eq!(friends, expected);
    }

    #[test]
    fn q3c_symmetric() {
        let mut relation = HashSet::from([(1, 2), (2, 2)]);
        symmetric_closure(&mut relation);
        assert_eq!(relation, HashSet::from([(1, 2), (2, 1), (2, 2)]));
    }

    #[test]
    fn q3d_combined() {
        let mut relation = HashSet::from([(1, 2), (2, 3), (4, 4)]);
        transitive_symmetric_closure(&mut relation);
        assert_eq!(
            relation,
            HashSet::from([
                (1, 1),
                (1, 2),
                (1, 3),
                (2, 1),
                (2, 2),
                (2, 3),
                (3, 1),
                (3, 2),
                (3, 3),
                (4, 4),
            ])
        );
    }

    #[test]
    fn q4_permutation() {
        struct Item(char);

        let input = "abcde".chars().map(Item).collect();
        let output = apply_permutation(input, &vec![1, 4, 2, 0, 3]);
        let actual: String = output.into_iter().map(|item| item.0).collect();
        assert_eq!(actual, "becad");
    }
}

fn main() {
    let strs = [
        "c", "kotlin", "scala", "perl", "f#", "c#", "rust", "c++", "lambda7b",
    ];
    let mut v = Vec::<String>::new();
    for s in strs.iter() {
        v.push(String::from(*s));
    }
    // note: strs is a vector containing values of type &str, which is a
    // "string slice", which can be copied so *s is safe.  But String type
    // are vectors underneath and can't be copied. s by itself has type &&str
    // so one * is required.
    //for s in &v { print!("{} ",s) }  println!();
    //let flipv = flip(&v);

    let flapv = flap(&v);
    for s in &flapv {
        print!("{} ", s)
    }
    println!();

    let v1 = vec!["ab", "cd", "ab", "xz"];
    let v2 = vec!["ef", "ab", "cd", "gh"];
    let rv3 = union(&v1, &v2);
    println!("{:?}", rv3); //{:?} prints anything that implements Debug trait
} // main
