
use core::ops::{Deref, DerefMut};


#[repr(C)]
pub struct Vec<T> {
    ptr: crate::OwningNonNull<T>,
    len: usize,
    cap: usize,
}

impl<T> Deref for Vec<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        unsafe {
            core::slice::from_raw_parts(self.ptr.as_ptr(), self.len)
        }
    }
}

impl<T> DerefMut for Vec<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe {
            core::slice::from_raw_parts_mut(self.ptr.as_mut(), self.len)
        }
    }
}

#[cfg(feature = "alloc")]
mod alloc_impls {
    use super::*;

    impl<T> From<alloc::vec::Vec<T>> for Vec<T> {
        #[inline]
        fn from(value: alloc::vec::Vec<T>) -> Self {
            let len = value.len();
            let cap = value.capacity();
            let ptr = core::mem::ManuallyDrop::new(value).as_mut_ptr();

            Self {
                ptr: unsafe { core::ptr::NonNull::new_unchecked(ptr) }.into(),
                len,
                cap,
            }
        }
    }

    impl<T> Into<alloc::vec::Vec<T>> for Vec<T> {
        #[inline]
        fn into(self) -> alloc::vec::Vec<T> {
            let mut this = core::mem::ManuallyDrop::new(self);
            unsafe {
                alloc::vec::Vec::from_raw_parts(this.ptr.as_mut(), this.len, this.cap)
            }
        }
    }

    impl<T> Drop for Vec<T> {
        #[inline]
        fn drop(&mut self) {
            unsafe {
                drop::<alloc::vec::Vec<T>>(core::ptr::read(self).into())
            }
        }
    }
}
