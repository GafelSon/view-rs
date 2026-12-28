//! A macOS OpenGL context that draws to no window.

use std::{ffi::c_void, ptr};

type Object = *mut c_void;

#[link(name = "OpenGL", kind = "framework")]
unsafe extern "C" {
    fn CGLChoosePixelFormat(attributes: *const i32, format: *mut Object, count: *mut i32) -> i32;
    fn CGLDestroyPixelFormat(format: Object) -> i32;
    fn CGLCreateContext(format: Object, share: Object, context: *mut Object) -> i32;
    fn CGLDestroyContext(context: Object) -> i32;
    fn CGLSetCurrentContext(context: Object) -> i32;
    fn CGLGetCurrentContext() -> Object;
}

const ACCELERATED: i32 = 73;
const PROFILE: i32 = 99;
const CORE_3_2: i32 = 0x3200;

pub struct Context(Object);

impl Context {
    pub fn new() -> Result<Self, String> {
        let attributes = [ACCELERATED, PROFILE, CORE_3_2, 0];
        let (mut format, mut count) = (ptr::null_mut(), 0);
        // SAFETY: the list ends in zero, and the other two are only written to.
        let status = unsafe { CGLChoosePixelFormat(attributes.as_ptr(), &mut format, &mut count) };
        if status != 0 || format.is_null() {
            return Err(format!(
                "no graphics processor offers OpenGL 3.2 ({status})"
            ));
        }
        let mut context = ptr::null_mut();
        // SAFETY: the format was just made, and is not used after it is destroyed.
        let status = unsafe {
            let status = CGLCreateContext(format, ptr::null_mut(), &mut context);
            CGLDestroyPixelFormat(format);
            status
        };
        if status != 0 {
            return Err(format!("could not start OpenGL ({status})"));
        }
        Ok(Self(context))
    }

    /// Makes this the current context until the result is dropped.
    pub fn enter(&self) -> Entered {
        // SAFETY: both are contexts, or null, which means none.
        unsafe {
            let before = CGLGetCurrentContext();
            CGLSetCurrentContext(self.0);
            Entered(before)
        }
    }
}

impl Drop for Context {
    /// Everything made in the context goes with it.
    fn drop(&mut self) {
        // SAFETY: the context is ours, and nothing uses it after this.
        unsafe { CGLDestroyContext(self.0) };
    }
}

/// Puts the earlier context back.
pub struct Entered(Object);

impl Drop for Entered {
    fn drop(&mut self) {
        // SAFETY: it was current before.
        unsafe { CGLSetCurrentContext(self.0) };
    }
}
