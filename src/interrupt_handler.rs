use crate::mmio::interrupt;

/// This interrupt handler is called from the `runtime_irq_handler` in `runtime.rs`.
/// 
/// The runtime itself handles the clearing interrupt flags, but this handler can behave
/// differently based on interrupt flags passed in.
#[unsafe(no_mangle)]
#[unsafe(link_section = ".iwram")]
fn interrupt_handler(_flags: interrupt::Flags) {
    // Handle interrupts here...
}
