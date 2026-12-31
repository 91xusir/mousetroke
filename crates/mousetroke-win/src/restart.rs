//! 重启与继任进程：有界等待旧进程退出，避免两个引擎争抢单实例。

/// 有界等待旧进程，超时或无权观察时不启动第二个引擎。
pub fn wait_for_previous(pids: &[u32]) -> Result<(), String> {
    use windows::Win32::Foundation::{CloseHandle, ERROR_INVALID_PARAMETER, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{OpenProcess, WaitForSingleObject, SYNCHRONIZATION_SYNCHRONIZE};
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    for &pid in pids.iter().filter(|&&p| p != 0) {
        unsafe {
            match OpenProcess(
                windows::Win32::System::Threading::PROCESS_ACCESS_RIGHTS(SYNCHRONIZATION_SYNCHRONIZE.0),
                false,
                pid,
            ) {
                Ok(handle) => {
                    let left = deadline.saturating_duration_since(std::time::Instant::now()).as_millis() as u32;
                    let status = WaitForSingleObject(handle, left);
                    let _ = CloseHandle(handle);
                    if status != WAIT_OBJECT_0 {
                        return Err("previous instance did not exit in time".into());
                    }
                }
                Err(e) if e.code() == windows::core::HRESULT::from_win32(ERROR_INVALID_PARAMETER.0) => {}
                Err(_) => return Err("cannot open previous instance".into()),
            }
        }
    }
    Ok(())
}
