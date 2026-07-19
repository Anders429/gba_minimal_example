pub const DISPCNT: *mut Control = 0x0400_0000 as *mut Control;
pub const DISPSTAT: *mut Status = 0x0400_0004 as *mut Status;

pub type Palette4 = [u16; 16];

#[derive(Debug)]
#[repr(transparent)]
pub struct Status(u16);

impl Status {
    pub const fn new() -> Self {
        Self(0)
    }

    pub const fn with_vblank_irq(self, enable: bool) -> Self {
        Self((self.0 & 0b1111_1111_1111_0111) | ((enable as u16) << 3))
    }
}

#[derive(Debug)]
#[repr(transparent)]
pub struct Control(u16);

impl Control {
    pub const fn new() -> Self {
        Self(0)
    }

    pub const fn with_bg_mode(self, mode: u8) -> Self {
        Self(self.0 & !7 | mode as u16)
    }

    pub const fn with_bg0(self, show: bool) -> Self {
        Self(self.0 & !(1 << 8) | ((show as u16) << 8))
    }
}