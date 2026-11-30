/* optional compiler directives to avoid certain non-essential warnings
#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(unused_parens)]
*/
use std::mem::{swap,replace,take};
use std::collections::{HashSet,HashMap};
use std::hash::Hash;
// your code can go before or after main.  make sure it's clearly marked.
// This main wont' compile until you've completed parts of your assignment.

fn main() {
  let strs = ["c","kotlin","scala","perl","f#","c#","rust","c++","lambda7b"];
  let mut v= Vec::<String>::new();
  for s in strs.iter() { v.push(String::from(*s)); }
  // note: strs is a vector containing values of type &str, which is a
  // "string slice", which can be copied so *s is safe.  But String type
  // are vectors underneath and can't be copied. s by itself has type &&str
  // so one * is required.
  //for s in &v { print!("{} ",s) }  println!();
  //let flipv = flip(&v);

  let flapv = flap(&v);
  for s in &flapv { print!("{} ",s) }  println!();

  let v1 = vec!["ab","cd","ab","xz"];
  let v2 = vec!["ef","ab","cd","gh"];
  let rv3 = union(&v1,&v2);
  println!("{:?}",rv3); //{:?} prints anything that implements Debug trait
} // main
