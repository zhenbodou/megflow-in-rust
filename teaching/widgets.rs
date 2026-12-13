// These small teaching models run offline in the book. They do not run the async graph.
#![cfg_attr(target_arch = "wasm32", no_std)]

#[cfg(target_arch = "wasm32")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

#[no_mangle]
pub extern "C" fn average(left: u8, right: u8) -> u32 {
    (u32::from(left) + u32::from(right)) / 2
}

#[no_mangle]
pub extern "C" fn dark(value: u32, threshold: u32) -> bool {
    value < threshold
}

// A one-slot FIFO. The producer may have one outstanding send.
// Flags keep this state separate from the UI and allow independent exercises.
const FULL: u32 = 1;
const PENDING: u32 = 2;
const CLOSED: u32 = 4;

#[no_mangle]
pub extern "C" fn transition(state: u32, action: u32) -> u32 {
    match action {
        0 if state & CLOSED == 0 && state & FULL == 0 => FULL,
        0 if state & CLOSED == 0 => FULL | PENDING,
        1 if state & PENDING != 0 => FULL,
        1 => state & CLOSED,
        2 if state & PENDING == 0 => state | CLOSED,
        _ => state,
    }
}

// The exercise accepts the numbers 0..=3 exactly once each.
#[no_mangle]
pub extern "C" fn next_expected(received: u32) -> u32 {
    received.trailing_ones().min(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundary() {
        assert_eq!(average(255, 255), 255);
        assert!(dark(average(99, 100), 100));
        assert!(!dark(average(80, 120), 100));
    }

    #[test]
    fn waiting_then_drain() {
        let blocked = transition(transition(0, 0), 0);
        assert_eq!(blocked, FULL | PENDING);
        let resumed = transition(blocked, 1);
        assert_eq!(resumed, FULL);
        let closing = transition(resumed, 2);
        assert_eq!(closing, CLOSED | FULL);
        assert_eq!(transition(closing, 1), CLOSED);
        assert_eq!(transition(CLOSED, 0), CLOSED);
    }

    #[test]
    fn flush_contiguous_prefix() {
        assert_eq!(next_expected(0b1100), 0);
        assert_eq!(next_expected(0b1101), 1);
        assert_eq!(next_expected(0b1111), 4);
    }
}
