//! EasyLazy - Lazy initialization made easy
//!
//! Looking at the available options for lazy initialization, I found that the most
//! required jumping through odd, unnecessary hoops.  EasyLazy aims to make lazy
//! initialization of a variable lightweight and easy.
//!
//! EasyLazy has only a few requirements:
//! - T must implement Clone
//! - T must implement Default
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
    use core::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn get_test() {
        let mut my_lazy_variable = Lazy::new(Box::new(|| 2 + 2));
        assert_eq!(my_lazy_variable.get(), 4);
    }

    #[test]
    fn calculation_runs_once_and_not_in_new() {
        let calls = alloc::sync::Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let mut lazy = Lazy::new(Box::new(move || counter.fetch_add(1, Ordering::SeqCst)));
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        lazy.get();
        lazy.get_mut();
        lazy.get();
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_panicking_calculation_is_run_again() {
        extern crate std;
        use std::panic::{catch_unwind, AssertUnwindSafe};

        let calls = alloc::sync::Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let mut lazy = Lazy::new(Box::new(move || {
            let call = counter.fetch_add(1, Ordering::SeqCst);
            assert!(call > 0, "first call fails");
            call
        }));
        assert!(catch_unwind(AssertUnwindSafe(|| lazy.get())).is_err());
        assert_eq!(lazy.get(), 1);
    }

    #[test]
    fn lazy_of_a_send_sync_value_is_send_sync() {
        fn send_sync<T: Send + Sync>() {}
        send_sync::<Lazy<u32>>();
    }

    #[test]
    fn a_default_value_is_never_produced() {
        #[derive(Clone)]
        struct NoDefault(u8);
        impl Default for NoDefault {
            fn default() -> Self {
                panic!("a default value was asked for")
            }
        }
        let mut lazy = Lazy::new(Box::new(|| NoDefault(7)));
        assert_eq!(lazy.get().0, 7);
        assert_eq!(lazy.get_mut().0, 7);
    }

    #[test]
    fn get_mut_test() {
        let mut my_lazy_variable = Lazy::new(Box::new(|| 2 + 2));
        let value = my_lazy_variable.get_mut();
        *value = 10;
        assert_eq!(my_lazy_variable.get(), 10);
    }
}
