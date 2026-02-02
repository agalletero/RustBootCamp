use anyhow::{Context, Result};
use std::io;
use std::os::raw::{c_int, c_uint, c_ulong};
use std::os::unix::io::RawFd;
use std::mem::zeroed;

// Incluir bindings generados por bindgen
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

/// Contador de performance de hardware (CPU cycles, cache misses, etc.)
/// 
/// Wrapper seguro que garantiza el cierre del FD incluso en caso de panic
pub struct PerfCounter {
    fd: RawFd,
    prev_value: u64,
}

impl PerfCounter {
    /// Crea un contador para un PID específico
    /// 
    /// # Seguridad
    /// Requiere CAP_PERFMON o ejecutarse como root para PIDs externos
    pub fn for_pid(pid: u32) -> Result<Self> {
        unsafe {
            let mut attr: perf_event_attr = zeroed();
            attr.type_ = perf_type_id_PERF_TYPE_HARDWARE as u32;
            attr.size = std::mem::size_of::<perf_event_attr>() as u32;
            // Contar ciclos de CPU
            attr.config = perf_hw_id_PERF_COUNT_HW_CPU_CYCLES as u64;
            // Habilitar kernelspace y userspace
            attr.set_exclude_kernel(0);
            attr.set_exclude_user(0);

            let fd = perf_event_open(&mut attr, pid as i32, -1, -1, 0);

            if fd < 0 {
                return Err(io::Error::last_os_error()
                    .into());
            }

            // Resetear y habilitar
            Self::ioctl(fd, PERF_EVENT_IOC_RESET as c_uint, 0)?;
            Self::ioctl(fd, PERF_EVENT_IOC_ENABLE as c_uint, 0)?;

            Ok(Self { 
                fd, 
                prev_value: 0 
            })
        }
    }

    /// Lee el valor actual del contador
    pub fn read(&mut self) -> Result<u64> {
        let mut value: u64 = 0;
        let ret = unsafe {
            libc::read(self.fd, &mut value as *mut _ as *mut libc::c_void, 8)
        };

        if ret != 8 {
            return Err(io::Error::last_os_error().into());
        }

        let delta = value - self.prev_value;
        self.prev_value = value;
        Ok(delta)
    }

    fn ioctl(fd: RawFd, cmd: c_uint, arg: c_int) -> Result<()> {
        let ret = unsafe { libc::ioctl(fd, cmd as c_ulong, arg) };
        if ret < 0 {
            return Err(io::Error::last_os_error().into());
        }
        Ok(())
    }
}

impl Drop for PerfCounter {
    fn drop(&mut self) {
        unsafe {
            // Deshabilitar antes de cerrar (buena práctica)
            libc::ioctl(self.fd, PERF_EVENT_IOC_DISABLE as c_ulong, 0);
            libc::close(self.fd);
        }
    }
}

// Implementar Send pero NO Sync (el FD no es thread-safe por defecto)
unsafe impl Send for PerfCounter {}
