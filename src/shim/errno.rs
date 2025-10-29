use ::core::cell::UnsafeCell;
use ::core::ffi::c_int;

#[no_mangle]
pub extern "C" fn po6_rt_errno_ptr() -> *mut c_int {
    struct Errno(UnsafeCell<c_int>);
    unsafe impl Sync for Errno {}
    // thread_local! {
    static ERRNO: Errno = Errno(UnsafeCell::new(0));
    // }

    ERRNO.0.get()
}
