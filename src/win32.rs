#![allow(non_camel_case_types, non_snake_case, dead_code)]

use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

pub type BOOL = i32;
pub type BYTE = u8;
pub type WORD = u16;
pub type DWORD = u32;
pub type UINT = u32;
pub type LONG = i32;
pub type ULONG = u32;
pub type HRESULT = i32;
pub type LRESULT = isize;
pub type WPARAM = usize;
pub type LPARAM = isize;
pub type ATOM = u16;
pub type COLORREF = u32;

pub type HWND = *mut c_void;
pub type HINSTANCE = *mut c_void;
pub type HMODULE = *mut c_void;
pub type HICON = *mut c_void;
pub type HCURSOR = *mut c_void;
pub type HBRUSH = *mut c_void;
pub type HPEN = *mut c_void;
pub type HFONT = *mut c_void;
pub type HDC = *mut c_void;
pub type HBITMAP = *mut c_void;
pub type HMENU = *mut c_void;
pub type HGDIOBJ = *mut c_void;
pub type HRGN = *mut c_void;
pub type HKEY = *mut c_void;
pub type HGLOBAL = *mut c_void;
pub type HANDLE = *mut c_void;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

pub const HKEY_CURRENT_USER: HKEY = (0x8000_0001u32 as i32 as isize) as HKEY;
pub const HKEY_LOCAL_MACHINE: HKEY = (0x8000_0002u32 as i32 as isize) as HKEY;
pub const KEY_READ: u32 = 0x0002_0019;
pub const ERROR_NO_MORE_ITEMS: i32 = 259;
pub const REG_SZ: u32 = 1;
pub const REG_DWORD: u32 = 4;
pub const REG_BINARY: u32 = 3;
pub const RRF_RT_REG_SZ: u32 = 0x0000_0002;
pub const RRF_RT_REG_DWORD: u32 = 0x0000_0010;
pub const RRF_RT_REG_BINARY: u32 = 0x0000_0008;

pub const CS_VREDRAW: u32 = 0x0001;
pub const CS_HREDRAW: u32 = 0x0002;
pub const CS_DBLCLKS: u32 = 0x0008;

pub const WS_OVERLAPPED: u32 = 0x0000_0000;
pub const WS_CAPTION: u32 = 0x00C0_0000;
pub const WS_SYSMENU: u32 = 0x0008_0000;
pub const WS_THICKFRAME: u32 = 0x0004_0000;
pub const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;
pub const WS_CLIPCHILDREN: u32 = 0x0200_0000;
pub const WS_OVERLAPPEDWINDOW: u32 =
  WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

pub const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;

pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_SHOWMINIMIZED: i32 = 2;
pub const SW_SHOWMAXIMIZED: i32 = 3;
pub const WPF_RESTORETOMAXIMIZED: u32 = 0x0002;

pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_SETFOCUS: u32 = 0x0007;
pub const WM_PAINT: u32 = 0x000F;
pub const WM_CLOSE: u32 = 0x0010;
pub const WM_ERASEBARKGROUND: u32 = 0x0014;
pub const WM_SETTINGCHANGE: u32 = 0x001A;
pub const WM_GETMINMAXINFO: u32 = 0x0024;
pub const WM_SETCURSOR: u32 = 0x0020;
pub const WM_CONTEXTMENU: u32 = 0x007B;
pub const WM_KEYDOWN: u32 = 0x0100;
pub const WM_TIMER: u32 = 0x0113;
pub const WM_VSCROLL: u32 = 0x0115;
pub const WM_MOUSEMOVE: u32 = 0x0200;
pub const WM_LBUTTONDOWN: u32 = 0x0201;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_LBUTTONDBLCLK: u32 = 0x0203;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_MOUSEWHEEL: u32 = 0x020A;
pub const WM_MOUSELEAVE: u32 = 0x02A3;
pub const WM_DPICHANGED: u32 = 0x02E0;
pub const WM_APP: u32 = 0x8000;

pub const HTCLIENT: isize = 1;

pub const SB_LINEUP: u16 = 0;
pub const SB_LINEDOWN: u16 = 1;
pub const SB_PAGEUP: u16 = 2;
pub const SB_PAGEDOWN: u16 = 3;
pub const SB_THUMBPOSITION: u16 = 4;
pub const SB_THUMBTRACK: u16 = 5;
pub const SB_TOP: u16 = 6;
pub const SB_BOTTOM: u16 = 7;
pub const SB_VERT: i32 = 1;

pub const SIF_RANGE: u32 = 0x0001;
pub const SIF_PAGE: u32 = 0x0002;
pub const SIF_POS: u32 = 0x0004;
pub const SIF_DISABLENOSCROLL: u32 = 0x0008;
pub const SIF_TRACKPOS: u32 = 0x0010;
pub const SIF_ALL: u32 = SIF_RANGE | SIF_PAGE | SIF_POS | SIF_TRACKPOS;

pub const VK_RETURN: usize = 0x0D;
pub const VK_PRIOR: usize = 0x21;
pub const VK_NEXT: usize = 0x22;
pub const VK_END: usize = 0x23;
pub const VK_HOME: usize = 0x24;
pub const VK_LEFT: usize = 0x25;
pub const VK_UP: usize = 0x26;
pub const VK_RIGHT: usize = 0x27;
pub const VK_DOWN: usize = 0x28;
pub const VK_F5: usize = 0x74;
pub const VK_CONTROL: i32 = 0x11;

pub const TME_LEAVE: u32 = 0x0000_0002;

pub const IDC_ARROW: usize = 32512;
pub const IDC_HAND: usize = 32649;

pub const DWMWA_TRANSITIONS_FORCEDISABLED: u32 = 3;
pub const DWMWA_USE_IMMERSIVE_DARK_MODE_OLD: u32 = 19;
pub const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;

pub const TRANSPARENT: i32 = 1;
pub const SRCCOPY: u32 = 0x00CC_0020;
pub const HALFTONE: i32 = 4;
pub const DIB_RGB_COLORS: u32 = 0;
pub const BI_RGB: u32 = 0;
pub const DC_BRUSH: i32 = 18;
pub const DC_PEN: i32 = 19;
pub const NULL_PEN: i32 = 8;
pub const NULL_BRUSH: i32 = 5;

pub const CLEARTYPE_QUALITY: u32 = 5;
pub const DEFAULT_CHARSET: u32 = 1;
pub const OUT_DEFAULT_PRECIS: u32 = 0;
pub const CLIP_DEFAULT_PRECIS: u32 = 0;
pub const FF_DONTCARE: u32 = 0;
pub const FW_NORMAL: i32 = 400;
pub const FW_MEDIUM: i32 = 500;
pub const FW_SEMIBOLD: i32 = 600;
pub const FW_BOLD: i32 = 700;

pub const DT_LEFT: u32 = 0x0000_0000;
pub const DT_CENTER: u32 = 0x0000_0001;
pub const DT_RIGHT: u32 = 0x0000_0002;
pub const DT_VCENTER: u32 = 0x0000_0004;
pub const DT_WORDBREAK: u32 = 0x0000_0010;
pub const DT_SINGLELINE: u32 = 0x0000_0020;
pub const DT_CALCRECT: u32 = 0x0000_0400;
pub const DT_NOPREFIX: u32 = 0x0000_0800;
pub const DT_END_ELLIPSIS: u32 = 0x0000_8000;
pub const DT_WORD_ELLIPSIS: u32 = 0x0004_0000;

pub const MF_STRING: u32 = 0x0000_0000;
pub const MF_GRAYED: u32 = 0x0000_0001;
pub const MF_SEPARATOR: u32 = 0x0000_0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_RETURNCMD: u32 = 0x0100;
pub const TPM_NONOTIFY: u32 = 0x0080;

pub const CF_UNICODETEXT: u32 = 13;
pub const GMEM_MOVEABLE: u32 = 0x0002;

pub const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
pub const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
pub const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

pub const INVALID_HANDLE_VALUE: HANDLE = (-1isize) as HANDLE;
pub const FILE_ATTRIBUTE_DIRECTORY: u32 = 0x0000_0010;
pub const GENERIC_READ: u32 = 0x8000_0000;

pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;

pub const MB_OK: u32 = 0x0000_0000;
pub const MB_ICONINFORMATION: u32 = 0x0000_0040;
pub const MB_ICONERROR: u32 = 0x0000_0010;

pub const COINIT_MULTITHREADED: u32 = 0x0;
pub const COINIT_APARTMENTTHREADED: u32 = 0x2;
pub const CLSCTX_INPROC_SERVER: u32 = 0x1;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct POINT {
  pub x: i32,
  pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SIZE {
  pub cx: i32,
  pub cy: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT {
  pub left: i32,
  pub top: i32,
  pub right: i32,
  pub bottom: i32,
}

impl RECT {
  #[inline]
  pub fn width(self) -> i32 {
    self.right - self.left
  }

  #[inline]
  pub fn height(self) -> i32 {
    self.bottom - self.top
  }

  #[inline]
  pub fn contains(self, x: i32, y: i32) -> bool {
    x >= self.left && x < self.right && y >= self.top && y < self.bottom
  }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WINDOWPLACEMENT {
  pub length: u32,
  pub flags: u32,
  pub show_cmd: u32,
  pub min_pos: POINT,
  pub max_pos: POINT,
  pub normal_pos: RECT,
}

impl Default for WINDOWPLACEMENT {
  fn default() -> Self {
    Self {
      length: std::mem::size_of::<Self>() as u32,
      flags: 0,
      show_cmd: SW_SHOWNORMAL as u32,
      min_pos: POINT::default(),
      max_pos: POINT::default(),
      normal_pos: RECT::default(),
    }
  }
}

#[repr(C)]
pub struct WNDCLASSEXW {
  pub cb_size: u32,
  pub style: u32,
  pub lpfn_wnd_proc: Option<unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT>,
  pub cb_cls_extra: i32,
  pub cb_wnd_extra: i32,
  pub h_instance: HINSTANCE,
  pub h_icon: HICON,
  pub h_cursor: HCURSOR,
  pub hbr_background: HBRUSH,
  pub lpsz_menu_name: *const u16,
  pub lpsz_class_name: *const u16,
  pub h_icon_sm: HICON,
}

#[repr(C)]
pub struct MSG {
  pub hwnd: HWND,
  pub message: u32,
  pub w_param: WPARAM,
  pub l_param: LPARAM,
  pub time: u32,
  pub pt: POINT,
}

#[repr(C)]
pub struct PAINTSTRUCT {
  pub hdc: HDC,
  pub f_erase: BOOL,
  pub rc_paint: RECT,
  pub f_restore: BOOL,
  pub f_inc_update: BOOL,
  pub rgb_reserved: [u8; 32],
}

#[repr(C)]
pub struct SCROLLINFO {
  pub cb_size: u32,
  pub f_mask: u32,
  pub n_min: i32,
  pub n_max: i32,
  pub n_page: u32,
  pub n_pos: i32,
  pub n_track_pos: i32,
}

#[repr(C)]
pub struct TRACKMOUSEEVENT {
  pub cb_size: u32,
  pub dw_flags: u32,
  pub hwnd_track: HWND,
  pub dw_hover_time: u32,
}

#[repr(C)]
pub struct MINMAXINFO {
  pub pt_reserved: POINT,
  pub pt_max_size: POINT,
  pub pt_max_position: POINT,
  pub pt_min_track_size: POINT,
  pub pt_max_track_size: POINT,
}

#[repr(C)]
pub struct BITMAPINFOHEADER {
  pub bi_size: u32,
  pub bi_width: i32,
  pub bi_height: i32,
  pub bi_planes: u16,
  pub bi_bit_count: u16,
  pub bi_compression: u32,
  pub bi_size_image: u32,
  pub bi_x_pels_per_meter: i32,
  pub bi_y_pels_per_meter: i32,
  pub bi_clr_used: u32,
  pub bi_clr_important: u32,
}

#[repr(C)]
pub struct BITMAPINFO {
  pub bmi_header: BITMAPINFOHEADER,
  pub bmi_colors: [u32; 1],
}

#[repr(C)]
pub struct FILETIME {
  pub dw_low_date_time: u32,
  pub dw_high_date_time: u32,
}

#[repr(C)]
pub struct SYSTEMTIME {
  pub w_year: u16,
  pub w_month: u16,
  pub w_day_of_week: u16,
  pub w_day: u16,
  pub w_hour: u16,
  pub w_minute: u16,
  pub w_second: u16,
  pub w_milliseconds: u16,
}

#[repr(C)]
pub struct WIN32_FIND_DATAW {
  pub dw_file_attributes: u32,
  pub ft_creation_time: FILETIME,
  pub ft_last_access_time: FILETIME,
  pub ft_last_write_time: FILETIME,
  pub n_file_size_high: u32,
  pub n_file_size_low: u32,
  pub dw_reserved0: u32,
  pub dw_reserved1: u32,
  pub c_file_name: [u16; 260],
  pub c_alternate_file_name: [u16; 14],
}

#[repr(C)]
pub struct OPENFILENAMEW {
  pub l_struct_size: u32,
  pub hwnd_owner: HWND,
  pub h_instance: HINSTANCE,
  pub lpstr_filter: *const u16,
  pub lpstr_custom_filter: *mut u16,
  pub n_max_custom_filter: u32,
  pub n_filter_index: u32,
  pub lpstr_file: *mut u16,
  pub n_max_file: u32,
  pub lpstr_file_title: *mut u16,
  pub n_max_file_title: u32,
  pub lpstr_initial_dir: *const u16,
  pub lpstr_title: *const u16,
  pub flags: u32,
  pub n_file_offset: u16,
  pub n_file_extension: u16,
  pub lpstr_def_ext: *const u16,
  pub l_cust_data: LPARAM,
  pub lpfn_hook: *const c_void,
  pub lp_template_name: *const u16,
  pub pv_reserved: *mut c_void,
  pub dw_reserved: u32,
  pub flags_ex: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GUID {
  pub data1: u32,
  pub data2: u16,
  pub data3: u16,
  pub data4: [u8; 8],
}

#[link(name = "kernel32")]
unsafe extern "system" {
  pub fn GetModuleHandleW(lp_module_name: *const u16) -> HMODULE;
  pub fn LoadLibraryW(lp_lib_file_name: *const u16) -> HMODULE;
  pub fn GetProcAddress(h_module: HMODULE, lp_proc_name: *const u8) -> *const c_void;
  pub fn GetEnvironmentVariableW(lp_name: *const u16, lp_buffer: *mut u16, n_size: u32) -> u32;
  pub fn FindFirstFileW(lp_file_name: *const u16, lp_find_file_data: *mut WIN32_FIND_DATAW) -> HANDLE;
  pub fn FindNextFileW(h_find_file: HANDLE, lp_find_file_data: *mut WIN32_FIND_DATAW) -> BOOL;
  pub fn FindClose(h_find_file: HANDLE) -> BOOL;
  pub fn FileTimeToLocalFileTime(lp_file_time: *const FILETIME, lp_local_file_time: *mut FILETIME) -> BOOL;
  pub fn FileTimeToSystemTime(lp_file_time: *const FILETIME, lp_system_time: *mut SYSTEMTIME) -> BOOL;
  pub fn CopyFileW(lp_existing_file_name: *const u16, lp_new_file_name: *const u16, b_fail_if_exists: BOOL) -> BOOL;
  pub fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> HGLOBAL;
  pub fn GlobalLock(h_mem: HGLOBAL) -> *mut c_void;
  pub fn GlobalUnlock(h_mem: HGLOBAL) -> BOOL;
}

#[link(name = "user32")]
unsafe extern "system" {
  pub fn RegisterClassExW(lpwcx: *const WNDCLASSEXW) -> ATOM;
  pub fn CreateWindowExW(
    dw_ex_style: u32,
    lp_class_name: *const u16,
    lp_window_name: *const u16,
    dw_style: u32,
    x: i32,
    y: i32,
    n_width: i32,
    n_height: i32,
    hwnd_parent: HWND,
    h_menu: HMENU,
    h_instance: HINSTANCE,
    lp_param: *mut c_void,
  ) -> HWND;
  pub fn DefWindowProcW(hwnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
  pub fn DestroyWindow(hwnd: HWND) -> BOOL;
  pub fn PostQuitMessage(n_exit_code: i32);
  pub fn GetMessageW(lp_msg: *mut MSG, hwnd: HWND, w_msg_filter_min: u32, w_msg_filter_max: u32) -> BOOL;
  pub fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
  pub fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
  pub fn PostMessageW(hwnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> BOOL;
  pub fn ShowWindow(hwnd: HWND, n_cmd_show: i32) -> BOOL;
  pub fn UpdateWindow(hwnd: HWND) -> BOOL;
  pub fn InvalidateRect(hwnd: HWND, lp_rect: *const RECT, b_erase: BOOL) -> BOOL;
  pub fn BeginPaint(hwnd: HWND, lp_paint: *mut PAINTSTRUCT) -> HDC;
  pub fn EndPaint(hwnd: HWND, lp_paint: *const PAINTSTRUCT) -> BOOL;
  pub fn GetClientRect(hwnd: HWND, lp_rect: *mut RECT) -> BOOL;
  pub fn GetWindowPlacement(hwnd: HWND, lpwndpl: *mut WINDOWPLACEMENT) -> BOOL;
  pub fn SetWindowPlacement(hwnd: HWND, lpwndpl: *const WINDOWPLACEMENT) -> BOOL;
  pub fn SetScrollInfo(hwnd: HWND, n_bar: i32, lpsi: *const SCROLLINFO, redraw: BOOL) -> i32;
  pub fn GetScrollInfo(hwnd: HWND, n_bar: i32, lpsi: *mut SCROLLINFO) -> BOOL;
  pub fn TrackMouseEvent(lp_event_track: *mut TRACKMOUSEEVENT) -> BOOL;
  pub fn GetCursorPos(lp_point: *mut POINT) -> BOOL;
  pub fn ClientToScreen(hwnd: HWND, lp_point: *mut POINT) -> BOOL;
  pub fn ScreenToClient(hwnd: HWND, lp_point: *mut POINT) -> BOOL;
  pub fn SetCursor(h_cursor: HCURSOR) -> HCURSOR;
  pub fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
  pub fn LoadIconW(h_instance: HINSTANCE, lp_icon_name: *const u16) -> HICON;
  pub fn CreatePopupMenu() -> HMENU;
  pub fn AppendMenuW(h_menu: HMENU, u_flags: u32, u_id_new_item: usize, lp_new_item: *const u16) -> BOOL;
  pub fn TrackPopupMenuEx(h_menu: HMENU, u_flags: u32, x: i32, y: i32, hwnd: HWND, lptpm: *const c_void) -> BOOL;
  pub fn DestroyMenu(h_menu: HMENU) -> BOOL;
  pub fn OpenClipboard(hwnd_new_owner: HWND) -> BOOL;
  pub fn EmptyClipboard() -> BOOL;
  pub fn SetClipboardData(u_format: u32, h_mem: HANDLE) -> HANDLE;
  pub fn CloseClipboard() -> BOOL;
  pub fn GetDpiForWindow(hwnd: HWND) -> u32;
  pub fn GetKeyState(n_virt_key: i32) -> i16;
  pub fn SetFocus(hwnd: HWND) -> HWND;
  pub fn SetWindowPos(hwnd: HWND, hwnd_insert_after: HWND, x: i32, y: i32, cx: i32, cy: i32, u_flags: u32) -> BOOL;
  pub fn SetTimer(hwnd: HWND, n_id_event: usize, u_elapse: u32, lp_timer_func: *const c_void) -> usize;
  pub fn KillTimer(hwnd: HWND, u_id_event: usize) -> BOOL;
  pub fn MessageBoxW(hwnd: HWND, lp_text: *const u16, lp_caption: *const u16, u_type: u32) -> i32;
  pub fn GetSystemMetrics(n_index: i32) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
  pub fn CreateCompatibleDC(hdc: HDC) -> HDC;
  pub fn DeleteDC(hdc: HDC) -> BOOL;
  pub fn CreateDIBSection(
    hdc: HDC,
    pbmi: *const BITMAPINFO,
    usage: u32,
    ppv_bits: *mut *mut c_void,
    h_section: HANDLE,
    offset: u32,
  ) -> HBITMAP;
  pub fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
  pub fn DeleteObject(ho: HGDIOBJ) -> BOOL;
  pub fn BitBlt(
    hdc: HDC,
    x: i32,
    y: i32,
    cx: i32,
    cy: i32,
    hdc_src: HDC,
    x1: i32,
    y1: i32,
    rop: u32,
  ) -> BOOL;
  pub fn StretchDIBits(
    hdc: HDC,
    x_dest: i32,
    y_dest: i32,
    dest_width: i32,
    dest_height: i32,
    x_src: i32,
    y_src: i32,
    src_width: i32,
    src_height: i32,
    lp_bits: *const c_void,
    lpbmi: *const BITMAPINFO,
    i_usage: u32,
    rop: u32,
  ) -> i32;
  pub fn SetStretchBltMode(hdc: HDC, mode: i32) -> i32;
  pub fn SetBkMode(hdc: HDC, mode: i32) -> i32;
  pub fn SetTextColor(hdc: HDC, color: COLORREF) -> COLORREF;
  pub fn SetDCBrushColor(hdc: HDC, color: COLORREF) -> COLORREF;
  pub fn SetDCPenColor(hdc: HDC, color: COLORREF) -> COLORREF;
  pub fn GetStockObject(i: i32) -> HGDIOBJ;
  pub fn CreateFontW(
    c_height: i32,
    c_width: i32,
    c_escapement: i32,
    c_orientation: i32,
    c_weight: i32,
    b_italic: u32,
    b_underline: u32,
    b_strike_out: u32,
    i_char_set: u32,
    i_out_precision: u32,
    i_clip_precision: u32,
    i_quality: u32,
    i_pitch_and_family: u32,
    psz_face_name: *const u16,
  ) -> HFONT;
  pub fn DrawTextW(hdc: HDC, lpch_text: *const u16, cch_text: i32, lprc: *mut RECT, format: u32) -> i32;
  pub fn RoundRect(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32, width: i32, height: i32) -> BOOL;
  pub fn Rectangle(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
  pub fn Ellipse(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32) -> BOOL;
  pub fn GetTextExtentPoint32W(hdc: HDC, lp_string: *const u16, c: i32, psizl: *mut SIZE) -> BOOL;
}

#[link(name = "dwmapi")]
unsafe extern "system" {
  pub fn DwmSetWindowAttribute(
    hwnd: HWND,
    dw_attribute: u32,
    pv_attribute: *const c_void,
    cb_attribute: u32,
  ) -> HRESULT;
}

#[link(name = "advapi32")]
unsafe extern "system" {
  pub fn RegOpenKeyExW(
    hkey: HKEY,
    lp_sub_key: *const u16,
    ul_options: u32,
    sam_desired: u32,
    phk_result: *mut HKEY,
  ) -> i32;
  pub fn RegEnumKeyExW(
    hkey: HKEY,
    dw_index: u32,
    lp_name: *mut u16,
    lpcch_name: *mut u32,
    lp_reserved: *mut u32,
    lp_class: *mut u16,
    lpcch_class: *mut u32,
    lpft_last_write_time: *mut FILETIME,
  ) -> i32;
  pub fn RegCloseKey(hkey: HKEY) -> i32;
  pub fn RegGetValueW(
    hkey: HKEY,
    lp_sub_key: *const u16,
    lp_value: *const u16,
    dw_flags: u32,
    pdw_type: *mut u32,
    pv_data: *mut c_void,
    pcb_data: *mut u32,
  ) -> i32;
  pub fn RegSetKeyValueW(
    hkey: HKEY,
    lp_sub_key: *const u16,
    lp_value_name: *const u16,
    dw_type: u32,
    lp_data: *const c_void,
    cb_data: u32,
  ) -> i32;
}

#[inline]
pub const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
  (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

#[inline]
pub fn make_int_resource(id: u16) -> *const u16 {
  id as usize as *const u16
}

#[inline]
pub fn loword(l: usize) -> u16 {
  (l & 0xFFFF) as u16
}

#[inline]
pub fn hiword_i16(l: usize) -> i16 {
  ((l >> 16) & 0xFFFF) as i16
}

#[inline]
pub fn get_x_lparam(lp: isize) -> i32 {
  (lp as i16) as i32
}

#[inline]
pub fn get_y_lparam(lp: isize) -> i32 {
  ((lp >> 16) as i16) as i32
}

#[inline]
pub fn scale_dpi(val: i32, dpi: u32) -> i32 {
  ((val as i64 * dpi as i64 + 48) / 96) as i32
}

pub fn to_wide(s: &str) -> Vec<u16> {
  let mut out: Vec<u16> = s.encode_utf16().collect();
  out.push(0);
  out
}

pub fn from_wide_slice(buf: &[u16]) -> String {
  let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
  String::from_utf16_lossy(&buf[..len])
}

pub fn get_env_string(name: &str) -> Option<String> {
  let w_name = to_wide(name);
  let mut buf = vec![0u16; 512];
  let len = unsafe { GetEnvironmentVariableW(w_name.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) };
  if len == 0 {
    return None;
  }
  if (len as usize) < buf.len() {
    Some(String::from_utf16_lossy(&buf[..len as usize]))
  } else {
    let mut big = vec![0u16; (len + 1) as usize];
    let len2 = unsafe { GetEnvironmentVariableW(w_name.as_ptr(), big.as_mut_ptr(), big.len() as u32) };
    if len2 > 0 && len2 < big.len() as u32 {
      Some(String::from_utf16_lossy(&big[..len2 as usize]))
    } else {
      None
    }
  }
}

pub fn copy_text_to_clipboard(hwnd: HWND, text: &str) -> bool {
  let wide = to_wide(text);
  let bytes = wide.len() * 2;
  unsafe {
    if OpenClipboard(hwnd) == 0 {
      return false;
    }
    EmptyClipboard();
    let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
    if hmem.is_null() {
      CloseClipboard();
      return false;
    }
    let ptr = GlobalLock(hmem) as *mut u16;
    if !ptr.is_null() {
      std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
      GlobalUnlock(hmem);
      SetClipboardData(CF_UNICODETEXT, hmem);
    }
    CloseClipboard();
    true
  }
}

// --- Lazy-loaded DLL wrappers (loaded only after first paint or on user action) ---

type ShellExecuteWFn = unsafe extern "system" fn(
  HWND,
  *const u16,
  *const u16,
  *const u16,
  *const u16,
  i32,
) -> HINSTANCE;
type GetSaveFileNameWFn = unsafe extern "system" fn(*mut OPENFILENAMEW) -> BOOL;
type CoInitializeExFn = unsafe extern "system" fn(*mut c_void, u32) -> HRESULT;
type CoUninitializeFn = unsafe extern "system" fn();
type CoCreateInstanceFn = unsafe extern "system" fn(
  *const GUID,
  *mut c_void,
  u32,
  *const GUID,
  *mut *mut c_void,
) -> HRESULT;
type CoTaskMemFreeFn = unsafe extern "system" fn(*mut c_void);
type SetPreferredAppModeFn = unsafe extern "system" fn(i32) -> i32;
type FlushMenuThemesFn = unsafe extern "system" fn();
type SetWindowThemeFn = unsafe extern "system" fn(HWND, *const u16, *const u16) -> HRESULT;

static SHELL_EXEC: OnceLock<Option<ShellExecuteWFn>> = OnceLock::new();
static SAVE_DLG: OnceLock<Option<GetSaveFileNameWFn>> = OnceLock::new();
static OLE32_FNS: OnceLock<Option<Ole32Api>> = OnceLock::new();
static UXTHEME_FNS: OnceLock<Option<UxThemeApi>> = OnceLock::new();

#[derive(Clone, Copy)]
pub struct Ole32Api {
  pub co_initialize_ex: CoInitializeExFn,
  pub co_uninitialize: CoUninitializeFn,
  pub co_create_instance: CoCreateInstanceFn,
  pub co_task_mem_free: CoTaskMemFreeFn,
}

#[derive(Clone, Copy)]
struct UxThemeApi {
  set_preferred_app_mode: SetPreferredAppModeFn,
  flush_menu_themes: FlushMenuThemesFn,
  set_window_theme: Option<SetWindowThemeFn>,
}

unsafe fn load_proc(dll: &str, sym: &[u8]) -> *const c_void {
  let w_dll = to_wide(dll);
  let hmod = unsafe { LoadLibraryW(w_dll.as_ptr()) };
  if hmod.is_null() {
    return null();
  }
  unsafe { GetProcAddress(hmod, sym.as_ptr()) }
}

pub fn shell_execute_open(hwnd: HWND, verb: &str, file: &str, params: Option<&str>) -> isize {
  let f = SHELL_EXEC.get_or_init(|| unsafe {
    let p = load_proc("shell32.dll", b"ShellExecuteW\0");
    if p.is_null() {
      None
    } else {
      Some(std::mem::transmute::<*const c_void, ShellExecuteWFn>(p))
    }
  });
  let Some(func) = *f else {
    return 0;
  };
  let w_verb = to_wide(verb);
  let w_file = to_wide(file);
  let w_params = params.map(to_wide);
  let p_params = w_params.as_ref().map_or(null(), |v| v.as_ptr());
  unsafe { func(hwnd, w_verb.as_ptr(), w_file.as_ptr(), p_params, null(), SW_SHOWNORMAL) as isize }
}

pub fn save_file_dialog(hwnd: HWND, default_name: &str, title: &str) -> Option<String> {
  let f = SAVE_DLG.get_or_init(|| unsafe {
    let p = load_proc("comdlg32.dll", b"GetSaveFileNameW\0");
    if p.is_null() {
      None
    } else {
      Some(std::mem::transmute::<*const c_void, GetSaveFileNameWFn>(p))
    }
  });
  let func = (*f)?;

  let mut file_buf = vec![0u16; 1024];
  let def_w: Vec<u16> = default_name.encode_utf16().collect();
  let copy_len = def_w.len().min(file_buf.len() - 1);
  file_buf[..copy_len].copy_from_slice(&def_w[..copy_len]);

  let filter: Vec<u16> = "JPEG Image (*.jpg)\0*.jpg;*.jpeg\0All Files (*.*)\0*.*\0\0"
    .encode_utf16()
    .collect();
  let def_ext = to_wide("jpg");
  let w_title = to_wide(title);

  let mut ofn = OPENFILENAMEW {
    l_struct_size: std::mem::size_of::<OPENFILENAMEW>() as u32,
    hwnd_owner: hwnd,
    h_instance: null_mut(),
    lpstr_filter: filter.as_ptr(),
    lpstr_custom_filter: null_mut(),
    n_max_custom_filter: 0,
    n_filter_index: 1,
    lpstr_file: file_buf.as_mut_ptr(),
    n_max_file: file_buf.len() as u32,
    lpstr_file_title: null_mut(),
    n_max_file_title: 0,
    lpstr_initial_dir: null(),
    lpstr_title: w_title.as_ptr(),
    flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
    n_file_offset: 0,
    n_file_extension: 0,
    lpstr_def_ext: def_ext.as_ptr(),
    l_cust_data: 0,
    lpfn_hook: null(),
    lp_template_name: null(),
    pv_reserved: null_mut(),
    dw_reserved: 0,
    flags_ex: 0,
  };

  if unsafe { func(&mut ofn) } != 0 {
    Some(from_wide_slice(&file_buf))
  } else {
    None
  }
}

pub fn ole32() -> Option<Ole32Api> {
  *OLE32_FNS.get_or_init(|| unsafe {
    let w_dll = to_wide("ole32.dll");
    let hmod = LoadLibraryW(w_dll.as_ptr());
    if hmod.is_null() {
      return None;
    }
    let p_init = GetProcAddress(hmod, b"CoInitializeEx\0".as_ptr());
    let p_uninit = GetProcAddress(hmod, b"CoUninitialize\0".as_ptr());
    let p_create = GetProcAddress(hmod, b"CoCreateInstance\0".as_ptr());
    let p_free = GetProcAddress(hmod, b"CoTaskMemFree\0".as_ptr());
    if p_init.is_null() || p_uninit.is_null() || p_create.is_null() || p_free.is_null() {
      return None;
    }
    Some(Ole32Api {
      co_initialize_ex: std::mem::transmute::<*const c_void, CoInitializeExFn>(p_init),
      co_uninitialize: std::mem::transmute::<*const c_void, CoUninitializeFn>(p_uninit),
      co_create_instance: std::mem::transmute::<*const c_void, CoCreateInstanceFn>(p_create),
      co_task_mem_free: std::mem::transmute::<*const c_void, CoTaskMemFreeFn>(p_free),
    })
  })
}

pub fn apply_preferred_app_dark_mode(hwnd: HWND, dark: bool) {
  let api = UXTHEME_FNS.get_or_init(|| unsafe {
    let w_dll = to_wide("uxtheme.dll");
    let hmod = LoadLibraryW(w_dll.as_ptr());
    if hmod.is_null() {
      return None;
    }
    let p_mode = GetProcAddress(hmod, 135usize as *const u8);
    let p_flush = GetProcAddress(hmod, 136usize as *const u8);
    let p_theme = GetProcAddress(hmod, b"SetWindowTheme\0".as_ptr());
    if p_mode.is_null() || p_flush.is_null() {
      return None;
    }
    Some(UxThemeApi {
      set_preferred_app_mode: std::mem::transmute::<*const c_void, SetPreferredAppModeFn>(p_mode),
      flush_menu_themes: std::mem::transmute::<*const c_void, FlushMenuThemesFn>(p_flush),
      set_window_theme: if p_theme.is_null() {
        None
      } else {
        Some(std::mem::transmute::<*const c_void, SetWindowThemeFn>(p_theme))
      },
    })
  });
  if let Some(ux) = api {
    unsafe {
      // PreferredAppMode: 2 = ForceDark, 3 = ForceLight
      (ux.set_preferred_app_mode)(if dark { 2 } else { 3 });
      (ux.flush_menu_themes)();
      if let Some(set_wt) = ux.set_window_theme {
        let sub = to_wide(if dark { "DarkMode_Explorer" } else { "Explorer" });
        let _ = set_wt(hwnd, sub.as_ptr(), null());
      }
    }
  }
}

pub fn apply_dwm_dark_titlebar(hwnd: HWND, dark: bool) {
  let val: BOOL = if dark { 1 } else { 0 };
  unsafe {
    let hr = DwmSetWindowAttribute(
      hwnd,
      DWMWA_USE_IMMERSIVE_DARK_MODE,
      (&val as *const BOOL).cast(),
      std::mem::size_of::<BOOL>() as u32,
    );
    if hr < 0 {
      let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE_OLD,
        (&val as *const BOOL).cast(),
        std::mem::size_of::<BOOL>() as u32,
      );
    }
  }
}

pub fn pick_folder_dialog(hwnd: HWND, title: &str) -> Option<String> {
  // Uses IFileOpenDialog via ole32.dll (loaded lazily) with FOS_PICKFOLDERS (0x20).
  let ole = ole32()?;
  const CLSID_FILE_OPEN_DIALOG: GUID = GUID {
    data1: 0xDC1C_5A9C,
    data2: 0xE88A,
    data3: 0x4DDE,
    data4: [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7],
  };
  const IID_IFILE_OPEN_DIALOG: GUID = GUID {
    data1: 0xD57C_7288,
    data2: 0xD4AD,
    data3: 0x4768,
    data4: [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60],
  };
  const FOS_PICKFOLDERS: u32 = 0x0000_0020;
  const FOS_FORCEFILESYSTEM: u32 = 0x0000_0040;
  const SIGDN_FILESYSPATH: u32 = 0x8005_8000;

  #[repr(C)]
  struct IFileOpenDialogVtbl {
    query_interface: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    show: unsafe extern "system" fn(*mut c_void, HWND) -> HRESULT,
    set_file_types: *const c_void,
    set_file_type_index: *const c_void,
    get_file_type_index: *const c_void,
    advise: *const c_void,
    unadvise: *const c_void,
    set_options: unsafe extern "system" fn(*mut c_void, u32) -> HRESULT,
    get_options: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
    set_default_folder: *const c_void,
    set_folder: *const c_void,
    get_folder: *const c_void,
    get_current_selection: *const c_void,
    set_file_name: *const c_void,
    get_file_name: *const c_void,
    set_title: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
    set_ok_button_label: *const c_void,
    set_file_name_label: *const c_void,
    get_result: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
  }

  #[repr(C)]
  struct IShellItemVtbl {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    bind_to_handler: *const c_void,
    get_parent: *const c_void,
    get_display_name: unsafe extern "system" fn(*mut c_void, u32, *mut *mut u16) -> HRESULT,
  }

  unsafe {
    let hr_init = (ole.co_initialize_ex)(null_mut(), COINIT_APARTMENTTHREADED);
    let need_uninit = hr_init == 0 || hr_init == 1;

    let mut dlg: *mut c_void = null_mut();
    let hr = (ole.co_create_instance)(
      &CLSID_FILE_OPEN_DIALOG,
      null_mut(),
      CLSCTX_INPROC_SERVER,
      &IID_IFILE_OPEN_DIALOG,
      &mut dlg,
    );
    if hr < 0 || dlg.is_null() {
      if need_uninit {
        (ole.co_uninitialize)();
      }
      return None;
    }

    let vtbl = &*(*(dlg as *const *const IFileOpenDialogVtbl));
    let mut opts = 0u32;
    let _ = (vtbl.get_options)(dlg, &mut opts);
    let _ = (vtbl.set_options)(dlg, opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
    let w_title = to_wide(title);
    let _ = (vtbl.set_title)(dlg, w_title.as_ptr());

    let mut result_path = None;
    if (vtbl.show)(dlg, hwnd) >= 0 {
      let mut item: *mut c_void = null_mut();
      if (vtbl.get_result)(dlg, &mut item) >= 0 && !item.is_null() {
        let item_vtbl = &*(*(item as *const *const IShellItemVtbl));
        let mut psz_path: *mut u16 = null_mut();
        if (item_vtbl.get_display_name)(item, SIGDN_FILESYSPATH, &mut psz_path) >= 0
          && !psz_path.is_null()
        {
          let mut len = 0usize;
          while *psz_path.add(len) != 0 {
            len += 1;
          }
          result_path = Some(String::from_utf16_lossy(std::slice::from_raw_parts(psz_path, len)));
          (ole.co_task_mem_free)(psz_path.cast());
        }
        (item_vtbl.release)(item);
      }
    }

    (vtbl.release)(dlg);
    if need_uninit {
      (ole.co_uninitialize)();
    }
    result_path
  }
}
