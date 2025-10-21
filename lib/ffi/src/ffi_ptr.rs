
use core::{marker::PhantomData, ptr::NonNull};


#[repr(transparent)]
pub struct OwningNonNull<T> {
    inner: NonNull<T>,
    _marker: PhantomData<T>,
}

impl<T> From<NonNull<T>> for OwningNonNull<T> {
    fn from(value: NonNull<T>) -> Self {
        unsafe { core::mem::transmute(value) }
    }
}

impl<T> OwningNonNull<T> {
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        self.inner.as_ptr()
    }

    #[inline]
    pub fn as_mut(&mut self) -> *mut T {
        unsafe { self.inner.as_mut() }
    }
}
