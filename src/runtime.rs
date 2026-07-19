//! Assembly runtime code.
//! 
//! Includes both the entrypoint and the interrupt handler.

use crate::mmio::{dma, waitstate, waitstate::{Cycles, PhiTerminalOutput}};

use core::arch::naked_asm;

const WAITCNT: waitstate::Control = waitstate::Control::new()
    .with_sram_wait_control(Cycles::_8)
    .with_wait_state_0_first_access(Cycles::_3)
    .with_wait_state_0_second_access(true)
    .with_wait_state_1_first_access(Cycles::_4)
    .with_wait_state_1_second_access(false)
    .with_wait_state_2_first_access(Cycles::_8)
    .with_wait_state_2_second_access(false)
    .with_phi_terminal_output(PhiTerminalOutput::Disabled)
    .with_prefetch(true);
const DMA_32_BIT_MEMCPY: dma::Control = dma::Control::new()
    .with_transfer_32bit(true)
    .with_enabled(true);
const DMA3_OFFSET: usize = 0x0000_00D4;

/// Entrypoint for the program.
/// 
/// This includes the header (including the `b 1f` that directs the GBA to the actual entrypoint),
/// all of the logic to load iwram/ewram initial values, initialization of the interrupt handler,
/// and finally calling into the `main()` function you define.
#[unsafe(naked)]
#[unsafe(no_mangle)]
#[instruction_set(arm::a32)]
#[unsafe(link_section = ".entrypoint")]
unsafe extern "C" fn __start() -> ! {
    naked_asm!(
        "b 1f",
        ".space 0xE0", /* space for header */
        "1:", /* post header */
        "mov r12, #{mmio_base}",
        "add r0, r12, #{waitcnt_offset}",
        "ldr r1, ={waitcnt_setting}",
        "strh r1, [r0]",

        /* iwram copy */
        "ldr r4, =__iwram_word_copy_count",
        "cmp r4, #0",
        "beq 2 f",
        "add r3, r12, #{dma3_offset}",
        "mov r5, #{dma3_setting}",
        "ldr r0, =__iwram_start",
        "ldr r2, =__iwram_position_in_rom",
        "str r2, [r3]", /* source */
        "str r0, [r3, #4]", /* destination */
        "strh r4, [r3, #8]", /* word count */
        "strh r5, [r3, #10]", /* set control bits */
        "2:",

        /* ewram copy */
        "ldr r4, =__ewram_word_copy_count",
        "cmp r4, #0",
        "beq 3 f",
        "add r3, r12, #{dma3_offset}",
        "mov r5, #{dma3_setting}",
        "ldr r0, =__ewram_start",
        "ldr r2, =__ewram_position_in_rom",
        "str r2, [r3]", /* source */
        "str r0, [r3, #4]", /* destination */
        "strh r4, [r3, #8]", /* word count */
        "strh r5, [r3, #10]", /* set control bits */
        "3:",

        /* bss zero */
        "ldr r4, =__bss_word_clear_count",
        "cmp r4, #0",
        "beq 4 f",
        "ldr r0, =__bss_start",
        "mov r2, #0",
        "2:",
        "str r2, [r0], #4",
        "subs r4, r4, #1",
        "bne 2b",
        "4:",

        /* assign the runtime irq handler */
        "ldr r1, ={runtime_irq_handler}",
        "str r1, [r12, #-4]",

         /* call to rust main */
        "ldr r0, =main",
        "bx r0",
        // main shouldn't return, but if it does just SoftReset
        "swi #0",
        mmio_base = const 0x0400_0000,
        waitcnt_offset = const 0x204,
        waitcnt_setting = const WAITCNT.to_u32(),
        dma3_offset = const DMA3_OFFSET,
        dma3_setting = const DMA_32_BIT_MEMCPY.to_u16(),
        runtime_irq_handler = sym runtime_irq_handler,
    )
}

/// The interrupt handler initialized in `__start` up above.
/// 
/// This will call the `interrupt_handler()` you define.
#[unsafe(naked)]
#[unsafe(no_mangle)]
#[instruction_set(arm::a32)]
#[unsafe(link_section = ".iwram.runtime.irq.handler")]
unsafe extern "C" fn runtime_irq_handler() {
    naked_asm!(
        // Load MMIO base.
        "mov r12, 0x04000000",
        // Read/Update IE and IF.
        "ldr r0, [r12, #0x200]!",
        "and r0, r0, r0, LSR #16",
        "strh r0, [r12, #2]",
        // Read/Update BIOS_IF.
        "ldr r1, [r12, #-0x208]!",
        "orr  r1, r1, r0",
        "strh r1, [r12]",
        // Call interrupt handler logic.
        "mrs r2, SPSR",
        "msr CPSR_c, #0b11011111", // Set CPU control to System.
        "push {{r2, lr}}",
        "ldr r3, =interrupt_handler",
        "add lr, pc, #0",
        "bx r3",
        "pop {{r2, lr}}",
        "msr CPSR_c, #0b11010010", // Set CPU control back to IRQ.
        "msr SPSR, r2",
        // Return.
        "bx lr",
    )
}
