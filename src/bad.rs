//! bad link list implementation
//!
//! I originally feel like to implement one with enum, but I ended up with one with null pointer.
//! So it's okay link list.
use std::ptr::null_mut;

pub struct List<T: Sized + 'static> {
    head: *mut Node<T>,
}

struct Node<T: Sized + 'static> {
    value: T,
    next: *mut Node<T>,
}

impl<T> List<T>
where
    T: Sized + 'static,
{
    pub fn new() -> Self {
        List { head: null_mut() }
    }
    /// insert a value after head
    pub fn insert(&mut self, value: T) {
        let mut new_node = Box::new(Node::new(value));
        new_node.next = self.head;
        self.head = Box::into_raw(new_node);
    }
    /// remove a value after head
    pub fn pop(&mut self) -> Option<T> {
        if self.head.is_null() {
            None
        } else {
            let head = unsafe { Box::from_raw(self.head) };
            self.head = head.next;
            Some(head.value)
        }
    }

    /// sort the list
    pub fn sort(&mut self)
    where
        T: Ord,
    {
        let head = self.head;
        self.head = unsafe { Node::merge_sort(head) };
    }

    pub fn iter<'a>(&'a self) -> ListIter<'a, T> {
        ListIter {
            current: unsafe { self.head.as_ref() },
        }
    }
}

macro_rules! next {
    ($node:ident) => {
        unsafe { &mut *$node }.next
    };
}

macro_rules! value {
    ($node:ident) => {
        unsafe { &mut *$node }.value
    };
}

impl<T> Node<T>
where
    T: Sized + 'static,
{
    fn new(value: T) -> Self {
        Node {
            value,
            next: null_mut(),
        }
    }
    fn leak(self) -> *mut Self {
        Box::into_raw(Box::new(self))
    }

    fn merge_sort(start: *mut Self) -> *mut Self
    where
        T: Ord,
    {
        if start.is_null() || next!(start).is_null() {
            return start;
        }

        let mut slow = start;
        let mut fast = next!(start);

        while !fast.is_null() {
            let next_fast = next!(fast);
            if next_fast.is_null() {
                break;
            }
            slow = next!(slow);
            fast = next!(next_fast);
        }

        let right = next!(slow);
        next!(slow) = null_mut();

        let left = Self::merge_sort(start);
        let right = Self::merge_sort(right);

        unsafe { Self::merge(left, right) }
    }

    unsafe fn merge(mut left: *mut Self, mut right: *mut Self) -> *mut Self
    where
        T: Ord,
    {
        let mut head: *mut Self = null_mut();
        let mut tail: *mut Self = null_mut();

        while !left.is_null() && !right.is_null() {
            let next_node = if value!(left) <= value!(right) {
                let temp = left;
                left = next!(left);
                temp
            } else {
                let temp = right;
                right = next!(right);
                temp
            };

            next!(next_node) = null_mut();

            if head.is_null() {
                head = next_node;
                tail = next_node;
            } else {
                next!(tail) = next_node;
                tail = next_node;
            }
        }

        // Attach remaining elements
        if !left.is_null() {
            if head.is_null() {
                head = left;
            } else {
                next!(tail) = left;
            }
        } else if !right.is_null() {
            if head.is_null() {
                head = right;
            } else {
                next!(tail) = right;
            }
        }

        head
    }
}

pub struct ListIter<'a, T>
where
    T: Sized + 'static,
{
    current: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for ListIter<'a, T>
where
    T: Sized + 'static,
{
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.current.map(|node| unsafe {
            self.current = node.next.as_ref().map(|ptr| &*ptr);
            &node.value
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sort() {
        let mut list = List::new();
        list.insert(3);
        list.insert(1);
        list.insert(4);
        list.insert(2);
        list.insert(5);

        list.sort();

        let result = list.iter().collect::<Vec<_>>();
        assert_eq!(result, vec![&1, &2, &3, &4, &5]);
    }
}
