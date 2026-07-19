pub const IME: *mut bool = 0x0400_0208 as *mut bool;
pub const IE: *mut Flags = 0x0400_0200 as *mut Flags;

#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct Flags(u16);

impl Flags {
    pub const fn new() -> Self {
        Self(0)
    }

    pub const fn with_vblank(self, enable: bool) -> Self {
        Self((self.0 & 0b1111_1111_1111_1110) | enable as u16)
    }
}
