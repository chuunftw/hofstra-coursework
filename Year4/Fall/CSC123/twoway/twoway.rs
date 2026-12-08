//!  **Rust Assignment 2.** Instructions are in the documentation for the [TwowayMap]
//! struct.
//!
//! Reading notes
//! - Each pair appears in both directions. Keep the maps in agreement and count
//!   each pair once in `size`.
//! - `Rc::clone` creates another owner of the same value. `as_ref` borrows
//!   the value, and `Rc::into_inner` gives it back when one strong owner remains.
//! - Read `forward_get` and `forward_remove` before writing their backward
//!   counterparts. Then trace what `set("Monday", 2)` does when Monday is
//!   paired with 1 and Tuesday is paired with 2.
//! - The Bimap link describes the harder variant. It uses indices into custom
//!   hash tables. This starter follows the TwowayMap instructions.
//!
//! TwowayMap docs and source:
//! https://cs.hofstra.edu/~cscccl/csc123/csc_7b_fc/target/doc/csc_7b_fc/twoway/index.html
//! Bimap docs:
//! https://cs.hofstra.edu/~cscccl/csc123/csc_7b_fc/target/doc/csc_7b_fc/bimap/index.html
//! Run from this folder in PowerShell after completing the three methods:
//! `rustc twoway.rs -o twoway.exe`, then `.\twoway.exe`.


use std::rc::Rc;
use std::collections::HashMap;
use std::hash::Hash;

/// For this assignment you are to complete the implementation of a two-way
/// hashmap (bijective hashmap) by implementing a data structure that contains
/// two hashmaps underneath, one in each direction.  The information in the two
/// maps must be consistent and reflect a one-to-one relationship. You must
/// be able to lookup and remove either value using the other.
/// Since the key and value will have to be stored in both maps, you should
/// use Rc.  I've defined the basic struct for you.
pub struct TwowayMap<TA,TB> {
  forward : HashMap<Rc<TA>,Rc<TB>>,
  backward: HashMap<Rc<TB>,Rc<TA>>,
  size : usize,
}

/// Complete the implementation of the bijective hashmap.  Essentially this
/// means completing the `set` function.
impl<TA:Hash+Eq, TB:Hash+Eq> TwowayMap<TA,TB> {
  /// creates a new twowaymap
  pub fn new() -> Self {
    TwowayMap {
      forward: HashMap::new(),
      backward:HashMap::new(),
      size: 0,
    }
  }//new

  /// insert or change the association between a and b.  Note you will have to
  /// remove previous associations for a and b in either map.  For example,
  /// if you map "Monday" to 1 and "Tuesday" to 2, and call .set("Monday",2),
  /// you will have to delete FOUR entries first before inserting the new ones.
  /// Please note, given an `x:Rc<T>`, `Rc::into_inner(x)` will return `Option<T>`,
  /// taking the value out IF there is only one strong reference count for the
  /// Rc.  Also, given a `x:&Rc<T>`, `x.as_ref()` will give you a `&T`.  This
  /// function should return the previously associated values.
  /// Study the functions that have already been defined for you for hints.
  pub fn set(&mut self, a:TA, b:TB) -> (Option<TA>,Option<TB>) {
  
    let rca = Rc::new(a);
    let rcb = Rc::new(b);
    let rcac = Rc::clone(&rca);
    let rcbc = Rc::clone(&rcb);
    // ... what else?
    (None,None)
  }//set

  /// this function has been defined for you. Note that because of
  /// deref coercion, it's ok to look up with a `&TA`, and not
  /// necessarily a `&Rc<TA>`.  However, you will have to apply the
  /// `as_ref()` transformation on the value that's looked up.
  pub fn forward_get(&self, x:&TA) -> Option<&TB> {
    self.forward.get(x).map(|y|y.as_ref())
  }

  /// complete the definition of this function
  pub fn backward_get(&self,x:&TB) -> Option<&TA> {
    None
  }

  /// This function has been defined for you.  Note that calling
  /// `Rc::into_inner` at the end will succeed because the duplicate
  /// has been removed from the backwards map.
  pub fn forward_remove(&mut self, x:&TA) -> Option<TB> {
    let bopt = self.forward.remove(x);
    if let Some(b) = &bopt {
      self.size-=1;
      self.backward.remove(b);
    }
    bopt.and_then(|x|Rc::into_inner(x))
  }

  /// complete the definition of this function
  pub fn backward_remove(&mut self, x:&TB) -> Option<TA> {
    None
  }

  /// this function has been defined for you
  pub fn len(&self) -> usize { self.size }
  
  /// this function has been defined for you
  pub fn iter<'t>(&'t self) -> impl Iterator<Item=(&'t TA, &'t TB)> {
    self.forward.iter().map(|(rca,rcb)|(rca.as_ref(),rcb.as_ref()))
  }
}

/// Run this main to test your program
pub fn main1() {
  let mut map = TwowayMap::new();
  map.set("Monday",1);
  map.set("Tuesday",2);
  map.set("Wednesday",3);
  map.set("Thursday",4);
  map.set("Friday",5);
  map.set("Saturday",6);
  map.set("Sunday",7);
  println!("{:?}", map.set("Sunday",0));
  for x in map.iter() {
    println!("{:?}",x);
  }


  println!("{:?}", map.backward_get(&1));
  println!("{:?}", map.backward_get(&7));
  println!("{:?}", map.backward_remove(&2));


  println!();
  map.set("Friday",6);
  for x in map.iter() {
    println!("{:?}",x);
  }

  map.set("Monday",1);
  println!("size {}", map.len());
}


// Standalone entry point for the professor's test driver.
fn main() {
    main1();
}

/*
MIT License

Copyright (c) 2024 Chuck Liang

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
*/
