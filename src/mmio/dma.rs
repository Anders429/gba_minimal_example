#[derive(Debug)]
#[repr(transparent)]
pub struct Control(u16);

impl Control {
    pub const fn new() -> Self {
        Self(0)
    }

    pub const fn with_transfer_32bit(self, value: bool) -> Self {
        Control((self.0 & !(1 << 10)) | ((value as u16) << 10))
    }

    pub const fn with_enabled(self, value: bool) -> Self {
        Control((self.0 & !(1 << 15)) | ((value as u16) << 15))
    }

    pub const fn to_u16(self) -> u16 {
        self.0
    }
}
