
use core::{fmt::{Debug, Display}, ops::{Deref, DerefMut}};


#[repr(transparent)]
pub struct String {
    inner: crate::Vec<u8>,
}

impl Deref for String {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        unsafe {
            core::str::from_utf8_unchecked(&*self.inner)
        }
    }
}

impl DerefMut for String {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe {
            core::str::from_utf8_unchecked_mut(&mut *self.inner)
        }
    }
}

impl Debug for String {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self)
    }
}

impl Display for String {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self)
    }
}

#[cfg(feature = "alloc")]
mod alloc_impls {
    use super::*;

    impl From<alloc::string::String> for String {
        fn from(value: alloc::string::String) -> Self {
            Self {
                inner: value.into_bytes().into(),
            }
        }
    }

    impl Into<alloc::string::String> for String {
        fn into(self) -> alloc::string::String {
            unsafe {
                alloc::string::String::from_utf8_unchecked(self.inner.into())
            }
        }
    }
}



#[cfg(test)]
mod alloc_tests {
    use super::*;

    use alloc::string::String as AllocString;

    #[test]
    fn general() {
        assert_eq!(size_of::<AllocString>(), size_of::<String>());
        assert_eq!(align_of::<AllocString>(), align_of::<String>());
    }
}
