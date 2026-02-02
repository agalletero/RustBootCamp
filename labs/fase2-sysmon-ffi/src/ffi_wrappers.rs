use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::io;
use libc;

/// Wrapper seguro para getenv(3)
pub fn get_env_var(key: &str) -> Option<String> {
    let c_key = match CString::new(key) {
        Ok(s) => s,
        Err(_) => return None,
    };

    unsafe {
        let ptr = libc::getenv(c_key.as_ptr());
        if ptr.is_null() {
            return None;
        }

        CStr::from_ptr(ptr)
            .to_str()
            .ok()
            .map(|s| s.to_string())
    }
}

/// Wrapper RAII para memoria mapeada (mmap)
pub struct MmapRegion {
    addr: *mut libc::c_void,
    len: usize,
}

impl MmapRegion {
    pub fn anonymous(len: usize) -> io::Result<Self> {
        unsafe {
            let addr = libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            );

            if addr == libc::MAP_FAILED {
                return Err(io::Error::last_os_error());
            }

            Ok(Self { addr, len })
        }
    }

    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        unsafe {
            std::slice::from_raw_parts_mut(self.addr as *mut u8, self.len)
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

impl Drop for MmapRegion {
    fn drop(&mut self) {
        unsafe {
            libc::munmap(self.addr, self.len);
        }
    }
}

/// Wrapper para gethostname
pub fn get_hostname() -> io::Result<String> {
    let mut buf = [0 as c_char; 256];
    let ret = unsafe {
        libc::gethostname(buf.as_mut_ptr(), buf.len())
    };

    if ret != 0 {
        return Err(io::Error::last_os_error());
    }

    let c_str = unsafe { CStr::from_ptr(buf.as_ptr()) };
    c_str.to_str()
        .map(|s| s.to_string())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid UTF-8 in hostname"))
}

/// Wrapper para sethostname
pub fn set_hostname(name: &str) -> io::Result<()> {
    let c_name = CString::new(name)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "null byte in hostname"))?;

    let ret = unsafe {
        libc::sethostname(c_name.as_ptr(), c_name.as_bytes().len())
    };

    if ret < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
