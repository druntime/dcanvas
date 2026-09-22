use std::panic;

use win_msgbox::Okay;

pub fn set_panic_hook() {
    panic::set_hook(Box::new(|info| {
        let message = if let Some(s) = info.payload().downcast_ref::<&str>() {
            format!("Error occurred: {s}.")
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            format!("Error occurred: {s}.")
        } else {
            format!("Error occurred.")
        };
        let _ = win_msgbox::error::<Okay>(&message)
            .default_desktop_only()
            .show();
    }));
}

pub fn hide_console() -> bool {
    unsafe { FreeConsole() == 0 }
}

pub fn is_ran_from_console() -> bool {
    unsafe {
        let mut buffer = [0u32; 1];
        let count = GetConsoleProcessList(buffer.as_mut_ptr(), 1);
        count != 1
    }
}

#[link(name = "Kernel32")]
extern "system" {
    fn GetConsoleProcessList(processList: *mut u32, count: u32) -> u32;
    fn FreeConsole() -> i32;
}
