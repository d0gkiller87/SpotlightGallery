use std::ffi::c_void;
use std::ptr::null_mut;

use crate::theme::ThemeMode;
use crate::win32::{
  ERROR_NO_MORE_ITEMS, HKEY, HKEY_CURRENT_USER, KEY_READ, REG_BINARY, REG_SZ, RRF_RT_REG_BINARY,
  RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
  RegSetKeyValueW, SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED, SW_SHOWNORMAL, WINDOWPLACEMENT,
  WPF_RESTORETOMAXIMIZED, to_wide,
};

const SETTINGS_SUBKEY: &str = "Software\\SpotlightGallery";
const SETTINGS_VALUE: &str = "Settings";
const SETTINGS_MAGIC: u32 = 0x5347_4C52;
const SETTINGS_VERSION: u16 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum FilterMode {
  All = 0,
  Desktop = 1,
  LockScreen = 2,
}

impl FilterMode {
  pub fn from_u8(v: u8) -> Self {
    match v {
      1 => Self::Desktop,
      2 => Self::LockScreen,
      _ => Self::All,
    }
  }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct StoredSettings {
  magic: u32,
  version: u16,
  theme_mode: u8,
  filter_mode: u8,
  placement: WINDOWPLACEMENT,
}

pub struct AppSettings {
  pub theme_mode: ThemeMode,
  pub filter_mode: FilterMode,
  pub placement: Option<WINDOWPLACEMENT>,
}

pub fn load_settings() -> AppSettings {
  let w_key = to_wide(SETTINGS_SUBKEY);
  let w_val = to_wide(SETTINGS_VALUE);
  let mut stored = std::mem::MaybeUninit::<StoredSettings>::zeroed();
  let mut size = std::mem::size_of::<StoredSettings>() as u32;

  let status = unsafe {
    RegGetValueW(
      HKEY_CURRENT_USER,
      w_key.as_ptr(),
      w_val.as_ptr(),
      RRF_RT_REG_BINARY,
      null_mut(),
      stored.as_mut_ptr().cast::<c_void>(),
      &mut size,
    )
  };

  if status == 0 && size as usize == std::mem::size_of::<StoredSettings>() {
    let s = unsafe { stored.assume_init() };
    if s.magic == SETTINGS_MAGIC
      && s.version == SETTINGS_VERSION
      && s.placement.length as usize == std::mem::size_of::<WINDOWPLACEMENT>()
    {
      return AppSettings {
        theme_mode: ThemeMode::from_u8(s.theme_mode),
        filter_mode: FilterMode::from_u8(s.filter_mode),
        placement: Some(s.placement),
      };
    }
  }

  AppSettings {
    theme_mode: ThemeMode::Auto,
    filter_mode: FilterMode::All,
    placement: None,
  }
}

pub fn save_settings(theme_mode: ThemeMode, filter_mode: FilterMode, mut wp: WINDOWPLACEMENT) {
  // Never save SW_SHOWMINIMIZED directly so next launch stays visible.
  if wp.show_cmd == SW_SHOWMINIMIZED as u32 {
    wp.show_cmd = if (wp.flags & WPF_RESTORETOMAXIMIZED) != 0 {
      SW_SHOWMAXIMIZED as u32
    } else {
      SW_SHOWNORMAL as u32
    };
  }

  let stored = StoredSettings {
    magic: SETTINGS_MAGIC,
    version: SETTINGS_VERSION,
    theme_mode: theme_mode as u8,
    filter_mode: filter_mode as u8,
    placement: wp,
  };

  let w_key = to_wide(SETTINGS_SUBKEY);
  let w_val = to_wide(SETTINGS_VALUE);
  unsafe {
    let _ = RegSetKeyValueW(
      HKEY_CURRENT_USER,
      w_key.as_ptr(),
      w_val.as_ptr(),
      REG_BINARY,
      (&stored as *const StoredSettings).cast::<c_void>(),
      std::mem::size_of::<StoredSettings>() as u32,
    );
  }
}

pub fn read_system_apps_use_light_theme() -> bool {
  read_registry_dword(
    "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
    "AppsUseLightTheme",
  )
  .map(|v| v != 0)
  .unwrap_or(true)
}

pub fn read_registry_dword(subkey: &str, value_name: &str) -> Option<u32> {
  read_registry_dword_in(HKEY_CURRENT_USER, subkey, value_name)
}

pub fn read_registry_dword_in(root: HKEY, subkey: &str, value_name: &str) -> Option<u32> {
  let w_key = to_wide(subkey);
  let w_val = to_wide(value_name);
  let mut val: u32 = 0;
  let mut size: u32 = std::mem::size_of::<u32>() as u32;
  let status = unsafe {
    RegGetValueW(
      root,
      w_key.as_ptr(),
      w_val.as_ptr(),
      RRF_RT_REG_DWORD,
      null_mut(),
      (&mut val as *mut u32).cast::<c_void>(),
      &mut size,
    )
  };
  if status == 0 { Some(val) } else { None }
}

pub fn read_registry_sz(subkey: &str, value_name: &str) -> Option<String> {
  read_registry_sz_in(HKEY_CURRENT_USER, subkey, value_name)
}

/// Writes a `REG_SZ` string value under `HKEY_CURRENT_USER`, creating the subkey if needed.
pub fn write_registry_sz(subkey: &str, value_name: &str, value: &str) -> bool {
  let w_key = to_wide(subkey);
  let w_val = to_wide(value_name);
  let w_data = to_wide(value);
  let byte_len = (w_data.len() * 2) as u32;
  let status = unsafe {
    RegSetKeyValueW(
      HKEY_CURRENT_USER,
      w_key.as_ptr(),
      w_val.as_ptr(),
      REG_SZ,
      w_data.as_ptr().cast::<c_void>(),
      byte_len,
    )
  };
  status == 0
}

pub fn read_registry_sz_in(root: HKEY, subkey: &str, value_name: &str) -> Option<String> {
  let w_key = to_wide(subkey);
  let w_val = to_wide(value_name);
  let mut byte_size: u32 = 0;

  let status = unsafe {
    RegGetValueW(
      root,
      w_key.as_ptr(),
      w_val.as_ptr(),
      RRF_RT_REG_SZ,
      null_mut(),
      null_mut(),
      &mut byte_size,
    )
  };
  if status != 0 || byte_size < 2 {
    return None;
  }

  let mut buf = vec![0u16; (byte_size as usize).div_ceil(2)];
  let status2 = unsafe {
    RegGetValueW(
      root,
      w_key.as_ptr(),
      w_val.as_ptr(),
      RRF_RT_REG_SZ,
      null_mut(),
      buf.as_mut_ptr().cast::<c_void>(),
      &mut byte_size,
    )
  };
  if status2 != 0 {
    return None;
  }

  let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
  Some(String::from_utf16_lossy(&buf[..len]))
}

pub fn enum_registry_subkeys(root: HKEY, subkey: &str) -> Vec<String> {
  let w_key = to_wide(subkey);
  let mut hkey: HKEY = null_mut();
  let status = unsafe { RegOpenKeyExW(root, w_key.as_ptr(), 0, KEY_READ, &mut hkey) };
  if status != 0 || hkey.is_null() {
    return Vec::new();
  }

  let mut names = Vec::new();
  let mut idx = 0u32;
  let mut buf = [0u16; 256];
  loop {
    let mut len = buf.len() as u32;
    let res = unsafe {
      RegEnumKeyExW(
        hkey,
        idx,
        buf.as_mut_ptr(),
        &mut len,
        null_mut(),
        null_mut(),
        null_mut(),
        null_mut(),
      )
    };
    if res == ERROR_NO_MORE_ITEMS {
      break;
    }
    if res == 0 {
      names.push(String::from_utf16_lossy(&buf[..len as usize]));
    }
    idx += 1;
  }

  unsafe {
    RegCloseKey(hkey);
  }
  names
}
