#[derive(Debug)]
#[repr(u32)]
pub enum Cycles {
    _4 = 0,
    _3 = 1,
    _2 = 2,
    _8 = 3,
}

#[derive(Debug)]
#[repr(u32)]
pub enum PhiTerminalOutput {
    Disabled = 0,
    _4_19 = 1,
    _8_38 = 2,
    _16_78 = 3,
}

#[derive(Debug)]
#[repr(transparent)]
pub struct Control(u32);

impl Control {
    pub const fn new() -> Self {
        Self(0)
    }

    pub const fn with_sram_wait_control(self, cycles: Cycles) -> Self {
        Self((self.0 & 0b1111_1111_1111_1100) | cycles as u32)
    }

    pub const fn with_wait_state_0_first_access(self, cycles: Cycles) -> Self {
        Self((self.0 & 0b1111_1111_1111_0011) | ((cycles as u32) << 2))
    }

    pub const fn with_wait_state_0_second_access(self, sequential: bool) -> Self {
        Self((self.0 & 0b1111_1111_1110_1111) | ((sequential as u32) << 4))
    }

    pub const fn with_wait_state_1_first_access(self, cycles: Cycles) -> Self {
        Self((self.0 & 0b1111_1111_1001_1111) | ((cycles as u32) << 5))
    }

    pub const fn with_wait_state_1_second_access(self, sequential: bool) -> Self {
        Self((self.0 & 0b1111_1111_0111_1111) | ((sequential as u32) << 7))
    }

    pub const fn with_wait_state_2_first_access(self, cycles: Cycles) -> Self {
        Self((self.0 & 0b1111_1100_1111_1111) | ((cycles as u32) << 8))
    }

    pub const fn with_wait_state_2_second_access(self, sequential: bool) -> Self {
        Self((self.0 & 0b1111_1011_1111_1111) | ((sequential as u32) << 10))
    }

    pub const fn with_phi_terminal_output(self, phi_terminal_output: PhiTerminalOutput) -> Self {
        Self((self.0 & 0b1110_0111_1111_1111) | ((phi_terminal_output as u32) << 11))
    }

    pub const fn with_prefetch(self, prefetch: bool) -> Self {
        Self((self.0 & 0b1011_1111_1111_1111) | ((prefetch as u32) << 14))
    }

    pub const fn to_u32(self) -> u32 {
        self.0
    }
}
