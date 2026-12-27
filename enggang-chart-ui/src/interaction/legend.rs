use std::collections::HashSet;
pub fn toggle(hidden:&HashSet<usize>,index:usize)->HashSet<usize>{let mut next=hidden.clone();if !next.insert(index){next.remove(&index);}next}

#[cfg(test)] mod tests {use super::*;#[test]fn toggles(){let a=HashSet::new();let b=toggle(&a,1);assert!(b.contains(&1));assert!(!toggle(&b,1).contains(&1));}}
