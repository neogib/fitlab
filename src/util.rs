pub trait Invalid: PartialEq + Sized {
    const INVALID: Self;

    fn is_invalid(&self) -> bool {
        *self == Self::INVALID
    }
}

macro_rules! impl_invalid {
    ($($t:ty),+) => {
        $(impl Invalid for $t {
            const INVALID: Self = <$t>::MAX;
        })+
    };
}

impl_invalid!(u8, u16, u32, i8, i16, i32);

pub fn valid<T: Invalid>(value: T) -> Option<T> {
    (!value.is_invalid()).then_some(value)
}
