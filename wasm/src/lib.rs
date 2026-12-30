//! The same hub inside the browser: play against bots without any server.
//! JavaScript writes a message in memory, calls `receive`, then reads `poll`.
use magouilles_core::hub::Hub;
use std::cell::RefCell;

thread_local! {
    static HUB: RefCell<Option<Hub>> = const { RefCell::new(None) };
    static BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[no_mangle]
pub extern "C" fn start(seed: f64) {
    HUB.set(Some(Hub::new(seed as u64)));
}

/// Room for a message of `len` bytes; returns where to write it.
#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    BUF.with_borrow_mut(|b| {
        b.clear();
        b.resize(len, 0);
        b.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn receive(now: f64) {
    let text = BUF.with_borrow(|b| String::from_utf8_lossy(b).into_owned());
    HUB.with_borrow_mut(|h| if let Some(h) = h { h.receive(1, &text, now as u64) });
}

/// Advance time. Returns the size of the newest state, 0 when nothing changed.
#[no_mangle]
pub extern "C" fn poll(now: f64) -> usize {
    HUB.with_borrow_mut(|h| {
        let Some(h) = h else { return 0 };
        h.tick(now as u64);
        // A log is asked for once; of the states, only the newest counts.
        let log = h.out.iter().position(|x| x.1.starts_with("{\"log\"")).map(|i| h.out.remove(i));
        let Some((_, text)) = log.or_else(|| h.out.drain(..).last()) else { return 0 };
        BUF.with_borrow_mut(|b| *b = text.into_bytes());
        BUF.with_borrow(|b| b.len())
    })
}

#[no_mangle]
pub extern "C" fn data() -> *const u8 {
    BUF.with_borrow(|b| b.as_ptr())
}
