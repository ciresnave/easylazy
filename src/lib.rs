//! EasyLazy - Lazy initialization made easy
//!
//! Looking at the available options for lazy initialization, I found that the most
//! required jumping through odd, unnecessary hoops.  EasyLazy aims to make lazy
//! initialization of a variable lightweight and easy.
//!
//! EasyLazy has only 3 requirements:
//! - T must implement Clone
//! - T must implement Default with a cheap operation
//! - The Lazy variable must be mutable so that it can be initialized
//! - The calculation must be Send and Sync
//!
//! Lazy is Send & Sync so long as T is Send & Sync.  Please make sure that your
//! calculation is also thread safe before assuming YOUR Lazy variable is Send &
//! Sync.

#![no_std]

extern crate alloc;
use alloc::boxed::Box;

/// A lazy variable of type T
pub struct Lazy<T>
where
    T: Clone + Default,
{
    /// The value of the lazy variable
    value: Option<T>,
    /// The function to call to calculate the value of the lazy variable
    calculation: Box<dyn Fn() -> T + Send + Sync>,
}

impl<T> Lazy<T>
where
    T: Clone + Default,
{
    /// Create a new Lazy variable
    ///
    /// # Arguments
    /// * `calculation` - The function to call to calculate the value of the lazy variable
    ///
    /// # Returns
    /// A new Lazy variable
    ///
    /// # Example
    /// ```
    /// use easylazy::Lazy;
    /// let mut my_lazy_variable = Lazy::new(Box::new(|| 10));
    /// // my_lazy_variable is uninitialized here
    /// assert_eq!(my_lazy_variable.get(), 10);
    /// ```
    pub fn new(calculation: Box<dyn Fn() -> T + Send + Sync>) -> Self {
        Self {
            value: None,
            calculation,
        }
    }

    /// Get the value of the lazy variable
    ///
    /// # Returns
    /// The value of the lazy variable
    ///
    /// # Example
    /// ```
    /// use easylazy::Lazy;
    /// let mut my_lazy_variable = Lazy::new(Box::new(|| 10));
    /// // my_lazy_variable is uninitialized here
    /// assert_eq!(my_lazy_variable.get(), 10);
    /// ```
    pub fn get(&mut self) -> T {
        self.get_mut().clone()
    }

    /// Get a mutable reference to the value of the lazy variable
    ///
    /// # Returns
    /// A mutable reference to the value of the lazy variable
    ///
    /// # Example
    /// ```
    /// use easylazy::Lazy;
    /// let mut my_lazy_variable = Lazy::new(Box::new(|| 2 + 2));
    /// // my_lazy_variable is uninitialized here
    /// *my_lazy_variable.get_mut() = 42;
    /// assert_eq!(my_lazy_variable.get(), 42);
    /// ```
    pub fn get_mut(&mut self) -> &mut T {
        let calculation = &self.calculation;
        self.value.get_or_insert_with(calculation)
    }
}

/// Compiles and runs the examples in the README.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;

/// The `Send` and `Sync` bounds of `Lazy` follow the stored closure.
///
/// ```compile_fail
/// let shared = std::rc::Rc::new(1);
/// let lazy = easylazy::Lazy::new(Box::new(move || *shared));
/// std::thread::spawn(move || lazy);
/// ```
#[cfg(doctest)]
pub struct SendRequiresASendClosure;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_test() {
        let mut my_lazy_variable = Lazy::new(Box::new(|| 2 + 2));
        assert_eq!(my_lazy_variable.get(), 4);
    }

    #[test]
    fn get_mut_test() {
        let mut my_lazy_variable = Lazy::new(Box::new(|| 2 + 2));
        let value = my_lazy_variable.get_mut();
        *value = 10;
        assert_eq!(my_lazy_variable.get(), 10);
    }
}
