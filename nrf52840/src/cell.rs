//! A mutex cell

use core::cell::RefCell;
use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicBool, Ordering};
use cortex_m::interrupt::Mutex;

/// A small mutex cell
pub struct MutexCell<T> {
    /// Marks if the cell is initialized
    initialized: AtomicBool,
    /// The value slot
    slot: Mutex<RefCell<MaybeUninit<T>>>,
}
impl<T> MutexCell<T> {
    /// Creates a new, empty mutex cell
    pub const fn zeroized() -> Self {
        Self { initialized: AtomicBool::new(false), slot: Mutex::new(RefCell::new(MaybeUninit::zeroed())) }
    }

    /// Creates a new, initialized mutex cell
    pub const fn new(value: T) -> Self {
        Self { initialized: AtomicBool::new(true), slot: Mutex::new(RefCell::new(MaybeUninit::new(value))) }
    }

    /// Whether the cell is empty or not
    pub fn is_empty(&self) -> bool {
        !self.initialized.load(Ordering::SeqCst)
    }

    /// Sets the value
    pub fn set(&self, value: T) {
        cortex_m::interrupt::free(|cs| {
            let slot = self.slot.borrow(cs);
            slot.borrow_mut().write(value);
            self.initialized.store(true, Ordering::SeqCst);
        })
    }

    /// Gets a copy of the value
    pub fn get(&self) -> T
    where
        T: Copy,
    {
        cortex_m::interrupt::free(|cs| {
            assert!(self.initialized.load(Ordering::SeqCst), "`MutexCell` is empty");
            let slot = self.slot.borrow(cs);

            // SAFETY: `self.initialized` ensures that the cell is initialized
            unsafe { slot.borrow().assume_init() }
        })
    }

    /// Updates the cell within the given short-lived scope
    ///
    /// # Important
    /// As this function pauses all interrupts, it is **crucial** that the scope returns as quickly as possible
    pub fn with_mut<Scope, Result>(&self, short_lived_scope: Scope) -> Result
    where
        Scope: FnOnce(&mut T) -> Result,
    {
        cortex_m::interrupt::free(|cs| {
            assert!(self.initialized.load(Ordering::SeqCst), "`MutexCell` is empty");
            let slot = self.slot.borrow(cs);
            let mut value = slot.borrow_mut();

            // SAFETY: `self.initialized` ensures that the cell is initialized
            short_lived_scope(unsafe { value.assume_init_mut() })
        })
    }

    /// Returns a pointer to the value in static storage
    ///
    /// # Important Safety Considerations
    /// Callers must keep CPU accesses to the buffer exclusive with DMA writes.
    pub fn raw_ptr_dma(&'static self) -> *mut T {
        cortex_m::interrupt::free(|cs| {
            assert!(self.initialized.load(Ordering::SeqCst), "`MutexCell` is empty");
            self.slot.borrow(cs).borrow_mut().as_mut_ptr()
        })
    }
}
