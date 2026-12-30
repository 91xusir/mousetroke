//! 显示器工作区枚举：手势列表面板按光标所在显示器的缩放与工作区布局。
use windows::core::BOOL;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

pub struct Screen {
    pub area: [i32; 4],
    pub scale: f32,
    pub primary: bool,
}

impl Screen {
    pub fn contains(&self, [x, y]: [i32; 2]) -> bool {
        let [l, t, r, b] = self.area;
        x >= l && x < r && y >= t && y < b
    }
}

pub fn all() -> Vec<Screen> {
    unsafe extern "system" fn visit(mon: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        let list = &mut *(data.0 as *mut Vec<Screen>);
        let mut mi = MONITORINFOEXW::default();
        mi.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(mon, &mut mi.monitorInfo).as_bool() {
            let r = mi.monitorInfo.rcWork;
            let mut x = 96;
            let mut y = 96;
            let _ = GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            list.push(Screen {
                area: [r.left, r.top, r.right, r.bottom],
                scale: (x as f32 / 96.).clamp(1., 4.),
                primary: mi.monitorInfo.dwFlags & 1 != 0,
            });
        }
        BOOL(1)
    }
    let mut list = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(visit), LPARAM(&mut list as *mut _ as isize));
    }
    if list.is_empty() {
        list.push(Screen { area: [0, 0, 800, 600], scale: 1., primary: true });
    }
    list
}
