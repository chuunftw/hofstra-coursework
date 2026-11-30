#![allow(dead_code, unused_variables)]

use std::collections::HashSet;
use std::hash::Hash;

// 1. Reverse each half, keeping the center element in place for odd lengths.
fn flap<T>(v: &Vec<T>) -> Vec<&T> {
    todo!("Implement flap");
}

// 2. Replace this temporary signature with your generic borrowed signature.
fn union<'a>(v1: &'a Vec<&str>, v2: &'a Vec<&str>) -> Vec<&'a &'a str> {
    todo!("Implement union");
}

// 3a. Explain the diagnostic from the handout's original attempt here.
// TODO

// 3b. Add inferred pairs until the relation is transitively closed.
fn transitive_closure(friends: &mut HashSet<(String, String)>) {
    todo!("Implement transitive closure");
}

// 3c. Add reverse pairs without cloning the whole set.
fn symmetric_closure<T: Clone + Hash + Eq>(relation: &mut HashSet<(T, T)>) {
    todo!("Implement symmetric closure");
}

// 3d. Add pairs until the relation satisfies both closure properties.
fn transitive_symmetric_closure<T: Clone + Hash + Eq>(relation: &mut HashSet<(T, T)>) {
    todo!("Implement the combined closure");
}

// 4. Move elements into permutation order in worst-case O(n) time.
fn apply_permutation<T>(mut a: Vec<T>, perm: &Vec<usize>) -> Vec<T> {
    todo!("Implement apply_permutation");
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
        todo!("Write your own test for the combined closure");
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
