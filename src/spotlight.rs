use std::cmp::Ordering as CmpOrdering;
use std::collections::HashMap;
use std::ffi::c_void;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::json::{self, JsonValue};
use crate::settings::{
  enum_registry_subkeys, read_registry_dword, read_registry_dword_in, read_registry_sz,
  read_registry_sz_in,
};
use crate::win32::{
  CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, FILE_ATTRIBUTE_DIRECTORY, FILETIME,
  FileTimeToLocalFileTime, FileTimeToSystemTime, FindClose, FindFirstFileW, FindNextFileW,
  GENERIC_READ, GUID, HKEY_LOCAL_MACHINE, HRESULT, HWND, INVALID_HANDLE_VALUE, PostMessageW,
  SYSTEMTIME, WIN32_FIND_DATAW, WM_APP, from_wide_slice, get_env_string, ole32, to_wide,
};

pub const WM_APP_CARD_READY: u32 = WM_APP + 1;
pub const WM_APP_SCAN_DONE: u32 = WM_APP + 2;

pub const THUMB_W: u32 = 704;
pub const THUMB_H: u32 = 396;
const MIN_IMAGE_BYTES: u64 = 32 * 1024;

const DESKTOP_WALLPAPER_SUBKEY: &str = "Control Panel\\Desktop";
const DESKTOP_CREATIVES_SUBKEY: &str =
  "Software\\Microsoft\\Windows\\CurrentVersion\\DesktopSpotlight\\Creatives";
const DESKTOP_SETTINGS_SUBKEY: &str =
  "Software\\Microsoft\\Windows\\CurrentVersion\\DesktopSpotlight\\Settings";
const LOCK_CDM_SUBKEY: &str =
  "Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager";
const LOCK_CREATIVE_SUBKEY: &str =
  "Software\\Microsoft\\Windows\\CurrentVersion\\Lock Screen\\Creative";
const LOCK_SUBSCRIPTION_SUBKEY: &str =
  "Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager\\Subscriptions\\338387";
const LOGON_CREATIVE_SUBKEY: &str =
  "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Authentication\\LogonUI\\Creative";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SourceKind {
  LockScreen,
  Desktop,
}

impl SourceKind {
  pub fn label(self) -> &'static str {
    match self {
      Self::LockScreen => "Lock Screen",
      Self::Desktop => "Desktop",
    }
  }

  pub fn sort_rank(self) -> u8 {
    match self {
      Self::LockScreen => 0,
      Self::Desktop => 1,
    }
  }
}

#[derive(Clone)]
pub struct ImageMeta {
  pub path: String,
  pub source: SourceKind,
  pub location: String,
  pub author: String,
  pub date_str: String,
  pub created_filetime: u64,
  pub is_active: bool,
  pub registry_key: Option<String>,
}

pub fn normalize_path_key(path: &str) -> String {
  let trimmed = path.trim();
  let stripped = trimmed.strip_prefix(r"\\?\").unwrap_or(trimmed);
  stripped.replace('/', "\\").to_lowercase()
}

pub fn sort_meta_cmp(a: &ImageMeta, b: &ImageMeta) -> CmpOrdering {
  b.is_active
    .cmp(&a.is_active)
    .then_with(|| b.created_filetime.cmp(&a.created_filetime))
    .then_with(|| a.source.sort_rank().cmp(&b.source.sort_rank()))
    .then_with(|| a.path.cmp(&b.path))
}

pub struct WallpaperCard {
  pub meta: ImageMeta,
  pub orig_width: u32,
  pub orig_height: u32,
  pub thumb_width: u32,
  pub thumb_height: u32,
  pub bgra_pixels: Vec<u8>,
}

#[derive(Default)]
struct InfoRecord {
  original_path: String,
  location: String,
  author: String,
  registry_key: Option<String>,
}

struct FileEntry {
  path: String,
  size: u64,
  created_ft: u64,
  date_str: String,
}

pub fn spawn_scan(hwnd: HWND, generation: usize) {
  let hwnd_val = hwnd as usize;
  std::thread::spawn(move || {
    run_scan(hwnd_val as HWND, generation);
  });
}

fn run_scan(hwnd: HWND, generation: usize) {
  let Some(local_app_data) = resolve_local_app_data() else {
    unsafe {
      PostMessageW(hwnd, WM_APP_SCAN_DONE, generation, 0);
    }
    return;
  };

  let lock_base = Path::new(&local_app_data)
    .join("Packages")
    .join("Microsoft.Windows.ContentDeliveryManager_cw5n1h2txyewy")
    .join("LocalState");
  let desktop_iris = Path::new(&local_app_data)
    .join("Packages")
    .join("MicrosoftWindows.Client.CBS_cw5n1h2txyewy")
    .join("LocalCache")
    .join("Microsoft")
    .join("IrisService");

  let mut lock_info: HashMap<String, InfoRecord> = HashMap::new();
  let mut lock_content_map: HashMap<String, String> = HashMap::new();
  populate_lock_screen_info(
    &lock_base.join("TargetedContentCache"),
    &mut lock_info,
    &mut lock_content_map,
  );

  let mut desktop_info: HashMap<String, InfoRecord> = HashMap::new();
  let desktop_creative_keys = populate_desktop_registry_info(&mut desktop_info);

  let mut candidates: Vec<ImageMeta> = Vec::new();
  collect_source_candidates(
    &lock_base.join("Assets"),
    SourceKind::LockScreen,
    &mut lock_info,
    &mut candidates,
  );
  collect_source_candidates(
    &desktop_iris,
    SourceKind::Desktop,
    &mut desktop_info,
    &mut candidates,
  );

  // Add any registry/JSON-referenced paths that live outside the standard scan folders.
  add_remaining_info_paths(SourceKind::LockScreen, lock_info, &mut candidates);
  add_remaining_info_paths(SourceKind::Desktop, desktop_info, &mut candidates);

  // Mark currently active Desktop and Lock Screen photos, pin them first, and attach registry keys.
  let (active_desktop, desktop_wallpaper_key) =
    resolve_active_desktop_key(&desktop_creative_keys, &candidates);
  let mut lock_reg_map: HashMap<String, String> = HashMap::new();
  let active_lock =
    resolve_active_lockscreen_key(&lock_content_map, &candidates, &mut lock_reg_map);
  for item in &mut candidates {
    let key = normalize_path_key(&item.path);
    match item.source {
      SourceKind::Desktop => {
        item.is_active = active_desktop.as_deref() == Some(key.as_str());
        if item.registry_key.is_none() && desktop_wallpaper_key.as_deref() == Some(key.as_str()) {
          item.registry_key = Some(format!("HKEY_CURRENT_USER\\{DESKTOP_WALLPAPER_SUBKEY}"));
        }
      }
      SourceKind::LockScreen => {
        item.is_active = active_lock.as_deref() == Some(key.as_str());
        if item.registry_key.is_none() {
          item.registry_key = lock_reg_map.get(&key).cloned();
        }
      }
    }
  }

  // Show active wallpapers first, then newest wallpapers first.
  candidates.sort_by(sort_meta_cmp);

  if candidates.is_empty() {
    unsafe {
      PostMessageW(hwnd, WM_APP_SCAN_DONE, generation, 0);
    }
    return;
  }

  let shared = Arc::new(candidates);
  let next_idx = Arc::new(AtomicUsize::new(0));
  let worker_count = shared.len().min(4);
  let hwnd_val = hwnd as usize;

  let mut handles = Vec::with_capacity(worker_count);
  for _ in 0..worker_count {
    let list = Arc::clone(&shared);
    let cursor = Arc::clone(&next_idx);
    handles.push(std::thread::spawn(move || {
      decode_worker(hwnd_val as HWND, generation, list, cursor);
    }));
  }

  for h in handles {
    let _ = h.join();
  }

  unsafe {
    PostMessageW(hwnd, WM_APP_SCAN_DONE, generation, 0);
  }
}

fn resolve_local_app_data() -> Option<String> {
  if let Some(p) = get_env_string("LOCALAPPDATA") {
    return Some(p);
  }
  get_env_string("USERPROFILE").map(|u| {
    PathBuf::from(u)
      .join("AppData")
      .join("Local")
      .to_string_lossy()
      .into_owned()
  })
}

fn populate_lock_screen_info(
  cache_dir: &Path,
  table: &mut HashMap<String, InfoRecord>,
  content_map: &mut HashMap<String, String>,
) {
  let mut files = Vec::new();
  walk_dir_win32(cache_dir, &mut files);

  for entry in files {
    if entry.size == 0 || entry.size > 2 * 1024 * 1024 {
      continue;
    }
    let Ok(text) = std::fs::read_to_string(&entry.path) else {
      continue;
    };
    let file_name = Path::new(&entry.path).file_name().and_then(|s| s.to_str());
    parse_lock_screen_json(&text, file_name, table, content_map);
  }
}

fn parse_lock_screen_json(
  text: &str,
  file_name: Option<&str>,
  table: &mut HashMap<String, InfoRecord>,
  content_map: &mut HashMap<String, String>,
) {
  let Some(root) = json::parse(text) else {
    return;
  };
  if root.get("name").and_then(JsonValue::as_str) != Some("LockScreen") {
    return;
  }
  let Some(img_path) = root
    .get_path(&["properties", "landscapeImage", "image"])
    .and_then(JsonValue::as_str)
  else {
    return;
  };
  if img_path.is_empty() {
    return;
  }

  let img_key = normalize_path_key(img_path);
  let content_id = root
    .get_path(&["properties", "onRender", "parameters", "ctx.contentId"])
    .and_then(JsonValue::as_str)
    .map(str::trim)
    .filter(|s| !s.is_empty())
    .map(str::to_string)
    .or_else(|| {
      file_name
        .and_then(|n| n.split('_').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
    });
  if let Some(cid) = content_id {
    content_map.insert(cid.to_lowercase(), img_key.clone());
  }

  let Some(items) = root.get("items").and_then(JsonValue::as_array) else {
    return;
  };
  for item in items {
    if item.get("entityId").is_none() {
      continue;
    }
    let location = item
      .get_path(&["properties", "description", "text"])
      .and_then(JsonValue::as_str)
      .unwrap_or("")
      .trim()
      .to_string();
    let author = item
      .get_path(&["properties", "copyright", "text"])
      .and_then(JsonValue::as_str)
      .unwrap_or("")
      .replace(" / ", ", ");
    table.insert(
      img_key,
      InfoRecord {
        original_path: img_path.to_string(),
        location,
        author,
        registry_key: None,
      },
    );
    break;
  }
}

fn populate_desktop_registry_info(table: &mut HashMap<String, InfoRecord>) -> Vec<String> {
  let Some(raw) = read_registry_sz(DESKTOP_CREATIVES_SUBKEY, "Creatives") else {
    return Vec::new();
  };
  parse_desktop_creatives_json(&raw, table)
}

fn parse_desktop_creatives_json(raw: &str, table: &mut HashMap<String, InfoRecord>) -> Vec<String> {
  let Some(root) = json::parse(raw) else {
    return Vec::new();
  };
  let Some(items) = root.as_array() else {
    return Vec::new();
  };

  let creative_reg_key = format!("HKEY_CURRENT_USER\\{DESKTOP_CREATIVES_SUBKEY}");
  let mut ordered_keys = Vec::with_capacity(items.len());
  for item in items {
    let Some(img_path) = item
      .get_path(&["ad", "landscapeImage", "asset"])
      .and_then(JsonValue::as_str)
    else {
      ordered_keys.push(String::new());
      continue;
    };
    if img_path.is_empty() {
      ordered_keys.push(String::new());
      continue;
    }
    let key = normalize_path_key(img_path);
    ordered_keys.push(key.clone());
    let location = item
      .get_path(&["ad", "iconHoverText"])
      .and_then(JsonValue::as_str)
      .and_then(|s| s.lines().next())
      .unwrap_or("")
      .trim()
      .to_string();
    let author = item
      .get_path(&["ad", "copyright"])
      .and_then(JsonValue::as_str)
      .unwrap_or("")
      .replace(" / ", ", ");
    table.insert(
      key,
      InfoRecord {
        original_path: img_path.to_string(),
        location,
        author,
        registry_key: Some(creative_reg_key.clone()),
      },
    );
  }
  ordered_keys
}

fn has_candidate_for_key(candidates: &[ImageMeta], source: SourceKind, key: &str) -> bool {
  candidates
    .iter()
    .any(|c| c.source == source && normalize_path_key(&c.path) == key)
}

fn resolve_active_desktop_key(
  desktop_creative_keys: &[String],
  candidates: &[ImageMeta],
) -> (Option<String>, Option<String>) {
  let wallpaper_key = read_registry_sz(DESKTOP_WALLPAPER_SUBKEY, "Wallpaper")
    .map(|wp| normalize_path_key(&wp))
    .filter(|k| !k.is_empty() && has_candidate_for_key(candidates, SourceKind::Desktop, k));

  if let Some(ref key) = wallpaper_key {
    return (Some(key.clone()), wallpaper_key);
  }

  let enabled = read_registry_dword(DESKTOP_SETTINGS_SUBKEY, "EnabledState");
  if enabled == Some(1)
    && let Some(idx) = read_registry_dword(DESKTOP_CREATIVES_SUBKEY, "ImageIndex")
    && let Some(key) = desktop_creative_keys.get(idx as usize)
    && !key.is_empty()
    && has_candidate_for_key(candidates, SourceKind::Desktop, key)
  {
    return (Some(key.clone()), None);
  }

  (None, None)
}

fn resolve_active_lockscreen_key(
  lock_content_map: &HashMap<String, String>,
  candidates: &[ImageMeta],
  lock_reg_map: &mut HashMap<String, String>,
) -> Option<String> {
  // Collect per-item HKLM LogonUI\Creative\<SID>\<timestamp> registry entries first.
  let mut logon_ts_map: HashMap<String, (u64, String)> = HashMap::new();
  let mut best_active_ts: Option<u64> = None;
  let mut best_active_logon_key: Option<String> = None;

  for sid in enum_registry_subkeys(HKEY_LOCAL_MACHINE, LOGON_CREATIVE_SUBKEY) {
    let sid_key = format!("{LOGON_CREATIVE_SUBKEY}\\{sid}");
    let sid_enabled =
      read_registry_dword_in(HKEY_LOCAL_MACHINE, &sid_key, "RotatingLockScreenEnabled") != Some(0);
    for child in enum_registry_subkeys(HKEY_LOCAL_MACHINE, &sid_key) {
      let leaf_key = format!("{sid_key}\\{child}");
      let Some(img) = read_registry_sz_in(HKEY_LOCAL_MACHINE, &leaf_key, "landscapeImage") else {
        continue;
      };
      let path_key = normalize_path_key(&img);
      if path_key.is_empty() || !has_candidate_for_key(candidates, SourceKind::LockScreen, &path_key)
      {
        continue;
      }

      let ts = child.parse::<u64>().unwrap_or(0);
      let full_reg = format!("HKEY_LOCAL_MACHINE\\{leaf_key}");
      let replace = logon_ts_map
        .get(&path_key)
        .is_none_or(|(prev_ts, _)| ts >= *prev_ts);
      if replace {
        logon_ts_map.insert(path_key.clone(), (ts, full_reg));
      }

      if sid_enabled
        && let Ok(parsed_ts) = child.parse::<u64>()
        && best_active_ts.is_none_or(|cur| parsed_ts > cur)
      {
        best_active_ts = Some(parsed_ts);
        best_active_logon_key = Some(path_key);
      }
    }
  }
  for (path_key, (_, full_reg)) in logon_ts_map {
    lock_reg_map.insert(path_key, full_reg);
  }

  // Windows 10 / some Windows 11 builds store the active Lock Screen path here.
  let creative_path_key = read_registry_sz(LOCK_CREATIVE_SUBKEY, "LandscapeAssetPath")
    .map(|p| normalize_path_key(&p))
    .filter(|k| !k.is_empty() && has_candidate_for_key(candidates, SourceKind::LockScreen, k));
  if let Some(ref k) = creative_path_key {
    lock_reg_map
      .entry(k.clone())
      .or_insert_with(|| format!("HKEY_CURRENT_USER\\{LOCK_CREATIVE_SUBKEY}"));
  }

  // Windows 11 ContentDeliveryManager tracks the active Lock Screen content ID.
  let cdm_path_key = read_registry_sz(LOCK_SUBSCRIPTION_SUBKEY, "ShortContentId")
    .and_then(|short_id| lock_content_map.get(&short_id.trim().to_lowercase()).cloned())
    .filter(|k| has_candidate_for_key(candidates, SourceKind::LockScreen, k));
  if let Some(ref k) = cdm_path_key {
    lock_reg_map
      .entry(k.clone())
      .or_insert_with(|| format!("HKEY_CURRENT_USER\\{LOCK_SUBSCRIPTION_SUBKEY}"));
  }

  if read_registry_dword(LOCK_CDM_SUBKEY, "RotatingLockScreenEnabled") == Some(0) {
    return None;
  }

  creative_path_key
    .or(cdm_path_key)
    .or(best_active_logon_key)
}

fn collect_source_candidates(
  dir: &Path,
  source: SourceKind,
  info_map: &mut HashMap<String, InfoRecord>,
  out: &mut Vec<ImageMeta>,
) {
  let mut files = Vec::new();
  walk_dir_win32(dir, &mut files);

  for file in files {
    if file.size < MIN_IMAGE_BYTES {
      continue;
    }
    if let Some((w, h)) = sniff_image_dimensions(&file.path)
      && !is_16_by_9(w, h)
    {
      continue;
    }
    let key = normalize_path_key(&file.path);
    let info = info_map.remove(&key).unwrap_or_default();
    out.push(ImageMeta {
      path: file.path,
      source,
      location: info.location,
      author: info.author,
      date_str: file.date_str,
      created_filetime: file.created_ft,
      is_active: false,
      registry_key: info.registry_key,
    });
  }
}

fn add_remaining_info_paths(
  source: SourceKind,
  info_map: HashMap<String, InfoRecord>,
  out: &mut Vec<ImageMeta>,
) {
  for (path_key, info) in info_map {
    let path = if info.original_path.is_empty() {
      path_key
    } else {
      info.original_path
    };
    let Ok(meta) = std::fs::metadata(&path) else {
      continue;
    };
    if !meta.is_file() || meta.len() < MIN_IMAGE_BYTES {
      continue;
    }
    if let Some((w, h)) = sniff_image_dimensions(&path)
      && !is_16_by_9(w, h)
    {
      continue;
    }
    let (created_ft, date_str) = stat_file_date(&path);
    out.push(ImageMeta {
      path,
      source,
      location: info.location,
      author: info.author,
      date_str,
      created_filetime: created_ft,
      is_active: false,
      registry_key: info.registry_key,
    });
  }
}

fn walk_dir_win32(dir: &Path, out: &mut Vec<FileEntry>) {
  let pattern = dir.join("*");
  let w_pattern = to_wide(&pattern.to_string_lossy());
  let mut data: WIN32_FIND_DATAW = unsafe { std::mem::zeroed() };
  let handle = unsafe { FindFirstFileW(w_pattern.as_ptr(), &mut data) };
  if handle == INVALID_HANDLE_VALUE {
    return;
  }

  loop {
    let name = from_wide_slice(&data.c_file_name);
    if name != "." && name != ".." {
      let full = dir.join(&name);
      if (data.dw_file_attributes & FILE_ATTRIBUTE_DIRECTORY) != 0 {
        walk_dir_win32(&full, out);
      } else {
        let size = ((data.n_file_size_high as u64) << 32) | (data.n_file_size_low as u64);
        let (created_ft, date_str) = format_filetime(&data.ft_creation_time);
        out.push(FileEntry {
          path: full.to_string_lossy().into_owned(),
          size,
          created_ft,
          date_str,
        });
      }
    }
    if unsafe { FindNextFileW(handle, &mut data) } == 0 {
      break;
    }
  }

  unsafe {
    FindClose(handle);
  }
}

fn stat_file_date(path: &str) -> (u64, String) {
  let w_path = to_wide(path);
  let mut data: WIN32_FIND_DATAW = unsafe { std::mem::zeroed() };
  let handle = unsafe { FindFirstFileW(w_path.as_ptr(), &mut data) };
  if handle == INVALID_HANDLE_VALUE {
    return (0, String::new());
  }
  let res = format_filetime(&data.ft_creation_time);
  unsafe {
    FindClose(handle);
  }
  res
}

fn format_filetime(ft: &FILETIME) -> (u64, String) {
  let raw = ((ft.dw_high_date_time as u64) << 32) | (ft.dw_low_date_time as u64);
  let mut local_ft = FILETIME {
    dw_low_date_time: 0,
    dw_high_date_time: 0,
  };
  let mut st = SYSTEMTIME {
    w_year: 0,
    w_month: 0,
    w_day_of_week: 0,
    w_day: 0,
    w_hour: 0,
    w_minute: 0,
    w_second: 0,
    w_milliseconds: 0,
  };
  unsafe {
    if FileTimeToLocalFileTime(ft, &mut local_ft) != 0
      && FileTimeToSystemTime(&local_ft, &mut st) != 0
    {
      return (
        raw,
        format!("{:04}/{:02}/{:02}", st.w_year, st.w_month, st.w_day),
      );
    }
  }
  (raw, String::new())
}

#[inline]
fn is_16_by_9(w: u32, h: u32) -> bool {
  if w == 0 || h == 0 || w <= h {
    return false;
  }
  w * 9 == h * 16
}

fn sniff_image_dimensions(path: &str) -> Option<(u32, u32)> {
  let mut file = File::open(path).ok()?;
  let mut buf = vec![0u8; 65_536];
  let n = file.read(&mut buf).ok()?;
  let data = &buf[..n];

  // PNG: 8-byte signature + IHDR chunk
  if data.len() >= 24 && &data[0..8] == b"\x89PNG\r\n\x1a\n" && &data[12..16] == b"IHDR" {
    let w = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
    let h = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
    return Some((w, h));
  }

  // JPEG: SOI (FF D8), walk top-level markers skipping segment payloads so EXIF thumbnails don't fool us.
  if data.len() >= 4 && data[0] == 0xFF && data[1] == 0xD8 {
    let mut i = 2usize;
    while i + 3 < data.len() {
      if data[i] != 0xFF {
        i += 1;
        continue;
      }
      while i < data.len() && data[i] == 0xFF {
        i += 1;
      }
      if i >= data.len() {
        break;
      }
      let marker = data[i];
      i += 1;
      if marker == 0xD9 || marker == 0xDA {
        break; // EOI or SOS
      }
      if marker == 0x00 || (0xD0..=0xD8).contains(&marker) || marker == 0x01 {
        continue;
      }
      if i + 1 >= data.len() {
        break;
      }
      let seg_len = u16::from_be_bytes([data[i], data[i + 1]]) as usize;
      if seg_len < 2 || i + seg_len > data.len() {
        break;
      }
      let is_sof = matches!(
        marker,
        0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
      );
      if is_sof && seg_len >= 7 {
        let h = u16::from_be_bytes([data[i + 3], data[i + 4]]) as u32;
        let w = u16::from_be_bytes([data[i + 5], data[i + 6]]) as u32;
        return Some((w, h));
      }
      i += seg_len;
    }
  }

  None
}

// --- Parallel WIC Decoder via lazily-loaded ole32.dll ---

const CLSID_WIC_IMAGING_FACTORY: GUID = GUID {
  data1: 0xCACA_F262,
  data2: 0x9370,
  data3: 0x4615,
  data4: [0xA1, 0x3B, 0x9F, 0x55, 0x39, 0xDA, 0x4C, 0x0A],
};
const IID_IWIC_IMAGING_FACTORY: GUID = GUID {
  data1: 0xEC5E_C8A9,
  data2: 0xC395,
  data3: 0x4314,
  data4: [0x9C, 0x77, 0x54, 0xD7, 0xA9, 0x35, 0xFF, 0x70],
};
const GUID_WIC_PIXEL_FORMAT_32BPP_BGRA: GUID = GUID {
  data1: 0x6FDD_C324,
  data2: 0x4E03,
  data3: 0x4BFE,
  data4: [0xB1, 0x85, 0x3D, 0x77, 0x76, 0x8D, 0xC9, 0x0F],
};

#[repr(C)]
struct IWICImagingFactoryVtbl {
  query_interface: *const c_void,
  add_ref: *const c_void,
  release: unsafe extern "system" fn(*mut c_void) -> u32,
  create_decoder_from_filename: unsafe extern "system" fn(
    *mut c_void,
    *const u16,
    *const GUID,
    u32,
    u32,
    *mut *mut c_void,
  ) -> HRESULT,
  create_decoder_from_stream: *const c_void,
  create_decoder_from_file_handle: *const c_void,
  create_component_info: *const c_void,
  create_decoder: *const c_void,
  create_encoder: *const c_void,
  create_palette: *const c_void,
  create_format_converter: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
  create_bitmap_scaler: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
}

#[repr(C)]
struct IWICBitmapDecoderVtbl {
  query_interface: *const c_void,
  add_ref: *const c_void,
  release: unsafe extern "system" fn(*mut c_void) -> u32,
  query_capability: *const c_void,
  initialize: *const c_void,
  get_container_format: *const c_void,
  get_decoder_info: *const c_void,
  copy_palette: *const c_void,
  get_metadata_query_reader: *const c_void,
  get_preview: *const c_void,
  get_color_contexts: *const c_void,
  get_thumbnail: *const c_void,
  get_frame_count: *const c_void,
  get_frame: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> HRESULT,
}

#[repr(C)]
struct IWICBitmapSourceVtbl {
  query_interface: *const c_void,
  add_ref: *const c_void,
  release: unsafe extern "system" fn(*mut c_void) -> u32,
  get_size: unsafe extern "system" fn(*mut c_void, *mut u32, *mut u32) -> HRESULT,
  get_pixel_format: *const c_void,
  get_resolution: *const c_void,
  copy_palette: *const c_void,
  copy_pixels: unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut u8) -> HRESULT,
}

#[repr(C)]
struct IWICBitmapScalerVtbl {
  query_interface: *const c_void,
  add_ref: *const c_void,
  release: unsafe extern "system" fn(*mut c_void) -> u32,
  get_size: *const c_void,
  get_pixel_format: *const c_void,
  get_resolution: *const c_void,
  copy_palette: *const c_void,
  copy_pixels: *const c_void,
  initialize: unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32, u32) -> HRESULT,
}

#[repr(C)]
struct IWICFormatConverterVtbl {
  query_interface: *const c_void,
  add_ref: *const c_void,
  release: unsafe extern "system" fn(*mut c_void) -> u32,
  get_size: *const c_void,
  get_pixel_format: *const c_void,
  get_resolution: *const c_void,
  copy_palette: *const c_void,
  copy_pixels: unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut u8) -> HRESULT,
  initialize: unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *const GUID,
    u32,
    *mut c_void,
    f64,
    u32,
  ) -> HRESULT,
}

unsafe fn release_com(ptr: *mut c_void) {
  if !ptr.is_null() {
    let vtbl = unsafe { &*(*(ptr as *const *const IWICBitmapSourceVtbl)) };
    unsafe { (vtbl.release)(ptr) };
  }
}

fn decode_worker(
  hwnd: HWND,
  generation: usize,
  list: Arc<Vec<ImageMeta>>,
  cursor: Arc<AtomicUsize>,
) {
  let Some(ole) = ole32() else {
    return;
  };
  unsafe {
    let hr_init = (ole.co_initialize_ex)(null_mut(), COINIT_MULTITHREADED);
    let need_uninit = hr_init == 0 || hr_init == 1;

    let mut factory: *mut c_void = null_mut();
    let hr = (ole.co_create_instance)(
      &CLSID_WIC_IMAGING_FACTORY,
      null_mut(),
      CLSCTX_INPROC_SERVER,
      &IID_IWIC_IMAGING_FACTORY,
      &mut factory,
    );
    if hr >= 0 && !factory.is_null() {
      loop {
        let idx = cursor.fetch_add(1, Ordering::Relaxed);
        if idx >= list.len() {
          break;
        }
        if let Some(card) = decode_one_wic(factory, &list[idx]) {
          let raw = Box::into_raw(Box::new(card));
          if PostMessageW(hwnd, WM_APP_CARD_READY, generation, raw as isize) == 0 {
            drop(Box::from_raw(raw));
          }
        }
      }
      release_com(factory);
    }

    if need_uninit {
      (ole.co_uninitialize)();
    }
  }
}

unsafe fn decode_one_wic(factory: *mut c_void, meta: &ImageMeta) -> Option<WallpaperCard> {
  let f_vtbl = unsafe { &*(*(factory as *const *const IWICImagingFactoryVtbl)) };
  let w_path = to_wide(&meta.path);

  let mut decoder: *mut c_void = null_mut();
  let hr = unsafe {
    (f_vtbl.create_decoder_from_filename)(
      factory,
      w_path.as_ptr(),
      null(),
      GENERIC_READ,
      0, // WICDecodeMetadataCacheOnDemand
      &mut decoder,
    )
  };
  if hr < 0 || decoder.is_null() {
    return None;
  }

  let mut frame: *mut c_void = null_mut();
  let d_vtbl = unsafe { &*(*(decoder as *const *const IWICBitmapDecoderVtbl)) };
  let hr_frame = unsafe { (d_vtbl.get_frame)(decoder, 0, &mut frame) };
  if hr_frame < 0 || frame.is_null() {
    unsafe { release_com(decoder) };
    return None;
  }

  let mut orig_w = 0u32;
  let mut orig_h = 0u32;
  let s_vtbl = unsafe { &*(*(frame as *const *const IWICBitmapSourceVtbl)) };
  let hr_size = unsafe { (s_vtbl.get_size)(frame, &mut orig_w, &mut orig_h) };
  if hr_size < 0 || !is_16_by_9(orig_w, orig_h) {
    unsafe {
      release_com(frame);
      release_com(decoder);
    }
    return None;
  }

  let mut scaler: *mut c_void = null_mut();
  let hr_sc = unsafe { (f_vtbl.create_bitmap_scaler)(factory, &mut scaler) };
  if hr_sc < 0 || scaler.is_null() {
    unsafe {
      release_com(frame);
      release_com(decoder);
    }
    return None;
  }

  let sc_vtbl = unsafe { &*(*(scaler as *const *const IWICBitmapScalerVtbl)) };
  // WICBitmapInterpolationModeFant = 3 (sharp high-quality downscaling)
  let hr_sc_init = unsafe { (sc_vtbl.initialize)(scaler, frame, THUMB_W, THUMB_H, 3) };
  if hr_sc_init < 0 {
    unsafe {
      release_com(scaler);
      release_com(frame);
      release_com(decoder);
    }
    return None;
  }

  let mut conv: *mut c_void = null_mut();
  let hr_cv = unsafe { (f_vtbl.create_format_converter)(factory, &mut conv) };
  if hr_cv < 0 || conv.is_null() {
    unsafe {
      release_com(scaler);
      release_com(frame);
      release_com(decoder);
    }
    return None;
  }

  let cv_vtbl = unsafe { &*(*(conv as *const *const IWICFormatConverterVtbl)) };
  let hr_cv_init = unsafe {
    (cv_vtbl.initialize)(
      conv,
      scaler,
      &GUID_WIC_PIXEL_FORMAT_32BPP_BGRA,
      0, // WICBitmapDitherTypeNone
      null_mut(),
      0.0,
      0, // WICBitmapPaletteTypeCustom
    )
  };
  if hr_cv_init < 0 {
    unsafe {
      release_com(conv);
      release_com(scaler);
      release_com(frame);
      release_com(decoder);
    }
    return None;
  }

  let stride = THUMB_W * 4;
  let total_bytes = (stride * THUMB_H) as usize;
  let mut pixels = vec![0u8; total_bytes];
  let hr_copy = unsafe { (cv_vtbl.copy_pixels)(conv, null(), stride, total_bytes as u32, pixels.as_mut_ptr()) };

  unsafe {
    release_com(conv);
    release_com(scaler);
    release_com(frame);
    release_com(decoder);
  }

  if hr_copy < 0 {
    return None;
  }

  Some(WallpaperCard {
    meta: meta.clone(),
    orig_width: orig_w,
    orig_height: orig_h,
    thumb_width: THUMB_W,
    thumb_height: THUMB_H,
    bgra_pixels: pixels,
  })
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sniffs_screenshot_jpeg_dimensions() {
    let dims = sniff_image_dimensions("screenshots/main_v0.1.jpg").expect("jpeg dims");
    assert!(dims.0 > 100 && dims.1 > 100);
  }

  #[test]
  fn wic_decodes_and_scales_screenshot() {
    let ole = ole32().expect("ole32");
    unsafe {
      let hr_init = (ole.co_initialize_ex)(null_mut(), COINIT_MULTITHREADED);
      let need_uninit = hr_init == 0 || hr_init == 1;
      let mut factory: *mut c_void = null_mut();
      let hr = (ole.co_create_instance)(
        &CLSID_WIC_IMAGING_FACTORY,
        null_mut(),
        CLSCTX_INPROC_SERVER,
        &IID_IWIC_IMAGING_FACTORY,
        &mut factory,
      );
      assert!(hr >= 0 && !factory.is_null(), "CoCreateInstance failed: {hr:#x}");

      // Test full WIC decode+scale+convert pipeline on a synthetic 16:9 check or verify frame size
      let f_vtbl = &*(*(factory as *const *const IWICImagingFactoryVtbl));
      let w_path = to_wide("screenshots/main_v0.1.jpg");
      let mut decoder: *mut c_void = null_mut();
      let hr_dec = (f_vtbl.create_decoder_from_filename)(
        factory,
        w_path.as_ptr(),
        null(),
        GENERIC_READ,
        0,
        &mut decoder,
      );
      assert!(hr_dec >= 0 && !decoder.is_null(), "decoder failed: {hr_dec:#x}");

      let d_vtbl = &*(*(decoder as *const *const IWICBitmapDecoderVtbl));
      let mut frame: *mut c_void = null_mut();
      let hr_fr = (d_vtbl.get_frame)(decoder, 0, &mut frame);
      assert!(hr_fr >= 0 && !frame.is_null(), "get_frame failed: {hr_fr:#x}");

      let s_vtbl = &*(*(frame as *const *const IWICBitmapSourceVtbl));
      let (mut w, mut h) = (0u32, 0u32);
      assert!((s_vtbl.get_size)(frame, &mut w, &mut h) >= 0);
      assert!(w > 100 && h > 100);

      let mut scaler: *mut c_void = null_mut();
      assert!((f_vtbl.create_bitmap_scaler)(factory, &mut scaler) >= 0);
      let sc_vtbl = &*(*(scaler as *const *const IWICBitmapScalerVtbl));
      assert!((sc_vtbl.initialize)(scaler, frame, THUMB_W, THUMB_H, 3) >= 0);

      let mut conv: *mut c_void = null_mut();
      assert!((f_vtbl.create_format_converter)(factory, &mut conv) >= 0);
      let cv_vtbl = &*(*(conv as *const *const IWICFormatConverterVtbl));
      assert!((cv_vtbl.initialize)(conv, scaler, &GUID_WIC_PIXEL_FORMAT_32BPP_BGRA, 0, null_mut(), 0.0, 0) >= 0);

      let mut buf = vec![0u8; (THUMB_W * THUMB_H * 4) as usize];
      assert!((cv_vtbl.copy_pixels)(conv, null(), THUMB_W * 4, buf.len() as u32, buf.as_mut_ptr()) >= 0);
      assert!(buf.iter().any(|&b| b != 0));

      release_com(conv);
      release_com(scaler);
      release_com(frame);
      release_com(decoder);
      release_com(factory);
      if need_uninit {
        (ole.co_uninitialize)();
      }
    }
  }

  #[test]
  fn normalizes_windows_paths() {
    assert_eq!(
      normalize_path_key(r" \\?\C:/Users/Test/Img.JPG "),
      r"c:\users\test\img.jpg"
    );
  }

  #[test]
  fn parses_lock_screen_content_id_and_metadata() {
    let raw = r#"{
      "name": "LockScreen",
      "properties": {
        "landscapeImage": { "image": "C:\\Assets\\img_active" },
        "onRender": {
          "parameters": { "ctx.contentId": "EF1E6E7E555E" }
        }
      },
      "items": [
        {
          "entityId": "1",
          "properties": {
            "description": { "text": "Amboseli National Park" },
            "copyright": { "text": "Photo / Author" }
          }
        }
      ]
    }"#;
    let mut table = HashMap::new();
    let mut content_map = HashMap::new();
    parse_lock_screen_json(raw, Some("ef1e6e7e555e_1"), &mut table, &mut content_map);

    assert_eq!(
      content_map.get("ef1e6e7e555e").map(String::as_str),
      Some(r"c:\assets\img_active")
    );
    let rec = table.get(r"c:\assets\img_active").expect("info record");
    assert_eq!(rec.location, "Amboseli National Park");
    assert_eq!(rec.author, "Photo, Author");
  }

  #[test]
  fn parses_desktop_creatives_in_index_order() {
    let raw = r#"[
      {"ad": {"landscapeImage": {"asset": "C:\\Iris\\a.jpg"}, "iconHoverText": "First\nMore", "copyright": "A / B"}},
      {"ad": {"landscapeImage": {"asset": "C:\\Iris\\b.jpg"}, "iconHoverText": "Second", "copyright": "C"}}
    ]"#;
    let mut table = HashMap::new();
    let keys = parse_desktop_creatives_json(raw, &mut table);
    assert_eq!(keys, vec![r"c:\iris\a.jpg", r"c:\iris\b.jpg"]);
    let rec = table.get(r"c:\iris\b.jpg").unwrap();
    assert_eq!(rec.location, "Second");
    assert_eq!(
      rec.registry_key.as_deref(),
      Some(r"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\DesktopSpotlight\Creatives")
    );
  }

  #[test]
  fn pins_active_items_first_then_newest() {
    let mut items = vec![
      ImageMeta {
        path: "d_new".into(),
        source: SourceKind::Desktop,
        location: String::new(),
        author: String::new(),
        date_str: String::new(),
        created_filetime: 300,
        is_active: false,
        registry_key: None,
      },
      ImageMeta {
        path: "l_active".into(),
        source: SourceKind::LockScreen,
        location: String::new(),
        author: String::new(),
        date_str: String::new(),
        created_filetime: 100,
        is_active: true,
        registry_key: None,
      },
      ImageMeta {
        path: "d_active".into(),
        source: SourceKind::Desktop,
        location: String::new(),
        author: String::new(),
        date_str: String::new(),
        created_filetime: 200,
        is_active: true,
        registry_key: None,
      },
      ImageMeta {
        path: "l_old".into(),
        source: SourceKind::LockScreen,
        location: String::new(),
        author: String::new(),
        date_str: String::new(),
        created_filetime: 50,
        is_active: false,
        registry_key: None,
      },
    ];
    items.sort_by(sort_meta_cmp);
    let ordered: Vec<&str> = items.iter().map(|i| i.path.as_str()).collect();
    assert_eq!(ordered, vec!["d_active", "l_active", "d_new", "l_old"]);
  }
}
