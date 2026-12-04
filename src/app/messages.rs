#[derive(Clone, Copy)]
#[repr(C)]
pub(super) struct Msg {
    hwnd: isize,
    pub(super) message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    point: Point,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn PeekMessageW(msg: *mut Msg, hwnd: isize, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
}

pub(super) const PM_REMOVE: u32 = 1;
pub(super) const WM_QUIT: u32 = 0x0012;

pub(super) fn peek_message() -> Option<Msg> {
    let mut message = std::mem::MaybeUninit::<Msg>::uninit();
    if unsafe { PeekMessageW(message.as_mut_ptr(), 0, 0, 0, PM_REMOVE) } == 0 {
        None
    } else {
        Some(unsafe { message.assume_init_read() })
    }
}

pub(super) fn dispatch(message: &Msg) {
    unsafe {
        TranslateMessage(message);
        DispatchMessageW(message);
    }
}
