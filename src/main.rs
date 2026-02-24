/*
 * QUESTION 1 CODE
 * Author: Nikolai Philipenko
 */

#[derive(Debug, PartialEq)]
pub enum LinkedList<T>{
	Tail,
	Head(T,Box<LinkedList<T>>),
}
use std::fmt;
use self::LinkedList::*;

impl<T> LinkedList<T>{
	/// return an empty linked list
	pub fn empty() -> Self {
		LinkedList::Tail
	}

	/// create a new linked list with a single node
	pub fn new(t: T) -> Self {
		LinkedList::Head(t, Box::new(LinkedList::empty()))
	}

	/// insert a new element on the front of the list
	pub fn push(self, t: T) -> Self {
		LinkedList::Head(t, Box::new(self))
	}

	/// insert a new element at the back of the list
	pub fn push_back(&mut self, t: T) {
		let mut next_node = self;
		loop {
			match next_node {
				Tail => {
					*next_node = LinkedList::Head(t, Box::new(LinkedList::Tail));
					break;
				},
				Head(_val, next) => {
					next_node = next;
				},
			}
		}
	}
}

impl<T: std::fmt::Display> fmt::Display for LinkedList<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[")?;
        let mut next_node = self;
		loop {
			match next_node {
				Tail => {
					break;
				},
				Head(val, next) => {
					write!(f, "{} ", val)?;
					next_node = next;
				},
			}
		}
        write!(f, "]")
    }
}

#[cfg(test)]
mod tests{
	use super::*;
	#[test]
	fn it_works(){
		let mut l = LinkedList::new(3);
		l= l.push(4);
		assert_eq!(l,Head(4,Box::new(Head(3,Box::new(Tail)))));

		l.push_back(2);
		assert_eq!(l,Head(4,Box::new(Head(3,Box::new(Head(2,Box::new(Tail)))))));


	}
}

fn main(){
	let mut list: LinkedList<i32> = LinkedList::empty();
	println!("Empty list: {}", list);

	list = list.push(1);
	list.push_back(2);
	list.push_back(3);
	list.push_back(4);
	list = list.push(0);
	list = list.push(-1);

	println!("My list: {}", list);
}