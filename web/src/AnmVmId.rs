// Port of AnmVmId.hpp (inline parts) and the inline helper defined after
// AnmManager.hpp. The out-of-line methods from AnmVmId.cpp (GetVm, SetInterrupt,
// SetFlag2, ClearFlag2, Release, SetSprite, SetSpriteWithAnm) belong to a later
// batch and are intentionally not declared here yet.

use crate::AnmManager::g_AnmRenderManagerView;

// C++ nested tag: AnmVmIdView::Uninitialized.
// Rust has no nested types outside traits, so the tag lives at module level.
pub struct Uninitialized;

impl Uninitialized {
    pub const fn new() -> Self {
        Uninitialized
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnmVmIdView {
    pub value: i32,
}

impl AnmVmIdView {
    // AnmVmIdView() { value = 0; }
    pub const fn new() -> Self {
        Self { value: 0 }
    }

    // explicit AnmVmIdView(Uninitialized) {}
    // The C++ constructor deliberately leaves value uninitialized. Rust cannot
    // hold an uninitialized i32 soundly, so we zero it; every caller overwrites
    // the value before observing it.
    pub const fn uninitialized(_: Uninitialized) -> Self {
        Self { value: 0 }
    }

    // AnmVmIdView(int initialValue) { value = initialValue; }
    pub const fn from_value(initialValue: i32) -> Self {
        Self {
            value: initialValue,
        }
    }

    // int operator==(AnmVmIdView other)
    // Also available through the derived PartialEq (a == b).
    pub fn operator_eq(&self, other: AnmVmIdView) -> i32 {
        if self.value == other.value {
            1
        } else {
            0
        }
    }

    // int operator++(int)
    // Native VM IDs increment as one modulo-32-bit word; the caller receives
    // the pre-increment value (postfix semantics).
    pub fn post_increment(&mut self) -> i32 {
        let previous = self.value;
        let nextBits = (self.value as u32).wrapping_add(1);
        self.value = nextBits as i32;
        previous
    }

    // Defined after AnmManager.hpp (inline in the header):
    // Marks the VM for deletion and clears this id.
    pub fn MarkForDeletionAndClear(&mut self) {
        let manager = unsafe { g_AnmRenderManagerView };
        if manager.is_null() {
            todo!(
                "AnmManager.cpp: g_AnmRenderManagerView is not initialized (MarkVmForDeletion not ported yet)"
            );
        }
        unsafe {
            (*manager).MarkVmForDeletion(*self);
        }
        self.value = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vm_id_constructors_and_equality() {
        let zero = AnmVmIdView::new();
        assert_eq!(zero.value, 0);
        assert!(zero == AnmVmIdView::default());
        assert_eq!(zero.operator_eq(AnmVmIdView::from_value(0)), 1);
        assert_eq!(zero.operator_eq(AnmVmIdView::from_value(5)), 0);
        assert_eq!(AnmVmIdView::from_value(0x1234).value, 0x1234);

        let uninit = AnmVmIdView::uninitialized(Uninitialized::new());
        assert_eq!(uninit.value, 0);
    }

    #[test]
    fn vm_id_postfix_increment_is_wrapping() {
        let mut id = AnmVmIdView::from_value(41);
        assert_eq!(id.post_increment(), 41);
        assert_eq!(id.value, 42);

        let mut max = AnmVmIdView::from_value(i32::MAX);
        assert_eq!(max.post_increment(), i32::MAX);
        assert_eq!(max.value, i32::MIN);

        let mut minusOne = AnmVmIdView::from_value(-1);
        assert_eq!(minusOne.post_increment(), -1);
        assert_eq!(minusOne.value, 0);

        // The manager skip-zero loop relies on post-increment to zero.
        let mut next = AnmVmIdView::from_value(-2);
        next.post_increment();
        assert_eq!(next.value, -1);
        next.post_increment();
        assert_eq!(next.value, 0);
        assert!(next == AnmVmIdView::new());
    }

    #[test]
    fn vm_id_layout() {
        assert_eq!(core::mem::size_of::<AnmVmIdView>(), 0x04);
    }
}
