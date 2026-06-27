//! Provides postfix in-place unary operators that the standard library lacks.

#![no_std]
#![deny(missing_docs)]

use core::ops::{Neg, Not};

/// Applies the logical or bitwise negation operator in place.
pub trait Toggle {
    /// Replaces the value with its negation (`!self`).
    fn toggle(&mut self);
}

impl<T: Not<Output = T> + Copy> Toggle for T {
    #[inline]
    fn toggle(&mut self) {
        *self = !*self;
    }
}

/// Applies the arithmetic negation operator in place.
pub trait Negate {
    /// Replaces the value with its negation (`-self`).
    fn negate(&mut self);
}

impl<T: Neg<Output = T> + Copy> Negate for T {
    #[inline]
    fn negate(&mut self) {
        *self = -*self;
    }
}

#[test]
fn test_toggle() {
    let mut flag = true;
    flag.toggle();
    assert!(!flag);
    flag.toggle();
    assert!(flag);
}

#[test]
fn test_negate() {
    let mut value = 5;
    value.negate();
    assert_eq!(value, -5);
    value.negate();
    assert_eq!(value, 5);
}
