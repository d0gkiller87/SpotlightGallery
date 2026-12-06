use std::collections::HashSet;
use std::path::Path;
use std::ptr::{null, null_mut};

use crate::settings::{
  FilterMode, load_settings, read_system_apps_use_light_theme, save_settings, write_registry_sz,
};
use crate::spotlight::{
  SourceKind, THUMB_H, THUMB_W, WallpaperCard, WM_APP_CARD_READY, WM_APP_SCAN_DONE,
  sort_meta_cmp, spawn_scan,
};
use crate::theme::{Palette, ThemeMode, resolve_palette};
use crate::win32::{
  AppendMenuW, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BeginPaint, BitBlt, CLEARTYPE_QUALITY,
  CLIP_DEFAULT_PRECIS, CW_USEDEFAULT, ClientToScreen, CopyFileW, CreateCompatibleDC,
  CreateDIBSection, CreateFontW,
  CreatePopupMenu, CreateWindowExW, DC_BRUSH, DC_PEN, DEFAULT_CHARSET, DIB_RGB_COLORS,
  DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
  DT_WORD_ELLIPSIS, DT_WORDBREAK, DWMWA_TRANSITIONS_FORCEDISABLED, DefWindowProcW, DeleteDC,
  DeleteObject, DestroyMenu, DestroyWindow, DispatchMessageW, DrawTextW, DwmSetWindowAttribute,
  Ellipse, EndPaint, FF_DONTCARE, FW_MEDIUM, FW_NORMAL, FW_SEMIBOLD, GetClientRect, GetCursorPos,
  GetDpiForWindow, GetKeyState, GetMessageW, GetModuleHandleW, GetScrollInfo, GetStockObject,
  GetSystemMetrics, GetTextExtentPoint32W, GetWindowPlacement, HALFTONE, HBITMAP, HDC, HFONT,
  HINSTANCE, HTCLIENT, HWND, IDC_ARROW, IDC_HAND, InvalidateRect, KillTimer, LPARAM, LRESULT,
  LoadCursorW, LoadIconW, MB_ICONERROR, MB_OK, MF_GRAYED, MF_SEPARATOR, MF_STRING, MINMAXINFO,
  MSG,
  MessageBoxW, NULL_BRUSH, NULL_PEN, OUT_DEFAULT_PRECIS, PAINTSTRUCT, POINT, PostMessageW,
  PostQuitMessage, RECT, RegisterClassExW, RoundRect, SB_BOTTOM, SB_LINEDOWN, SB_LINEUP,
  SB_PAGEDOWN, SB_PAGEUP, SB_THUMBPOSITION, SB_THUMBTRACK, SB_TOP, SB_VERT, SCROLLINFO, SIF_ALL,
  SIF_PAGE, SIF_POS, SIF_RANGE, SIZE, SRCCOPY, SWP_NOACTIVATE, SWP_NOZORDER, SW_SHOWNORMAL,
  ScreenToClient, SelectObject, SetBkMode, SetCursor, SetDCBrushColor, SetDCPenColor, SetFocus,
  SetScrollInfo, SetStretchBltMode, SetTextColor, SetTimer, SetWindowPlacement, SetWindowPos,
  ShowWindow, StretchDIBits, TME_LEAVE, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
  TRACKMOUSEEVENT, TRANSPARENT, TrackMouseEvent, TrackPopupMenuEx, TranslateMessage,
  UpdateWindow, VK_CONTROL, VK_DOWN, VK_END, VK_F5, VK_HOME, VK_LEFT, VK_NEXT, VK_PRIOR,
  VK_RETURN, VK_RIGHT, VK_UP, WINDOWPLACEMENT, WM_APP, WM_CLOSE, WM_CONTEXTMENU, WM_DESTROY,
  WM_DPICHANGED, WM_ERASEBARKGROUND, WM_GETMINMAXINFO, WM_KEYDOWN, WM_LBUTTONDBLCLK,
  WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSELEAVE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT,
  WM_RBUTTONUP, WM_SETCURSOR, WM_SETFOCUS, WM_SETTINGCHANGE, WM_SIZE, WM_TIMER, WM_VSCROLL,
  WNDCLASSEXW, WPARAM, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW, WS_VSCROLL,
  apply_dwm_dark_titlebar, apply_preferred_app_dark_mode, copy_text_to_clipboard,
  get_env_string, get_x_lparam, get_y_lparam, hiword_i16, loword, make_int_resource,
  pick_folder_dialog, save_file_dialog, scale_dpi, shell_execute_open, to_wide,
};

const WM_APP_START_SCAN: u32 = WM_APP + 10;
const TIMER_TOAST_CLEAR: usize = 1;

const MENU_CMD_OPEN: u32 = 1001;
const MENU_CMD_SAVE_AS: u32 = 1002;
const MENU_CMD_REVEAL: u32 = 1003;
const MENU_CMD_COPY_INFO: u32 = 1004;
const MENU_CMD_OPEN_REGISTRY: u32 = 1005;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HitTarget {
  None,
  FilterAll,
  FilterDesktop,
  FilterLockScreen,
  BtnExportAll,
  BtnRefresh,
  BtnTheme,
  Card(usize),
  CardSaveBtn(usize),
  CardRevealBtn(usize),
}

struct HeaderHitRects {
  header_h: i32,
  filter_all: RECT,
  filter_desktop: RECT,
  filter_lock: RECT,
  btn_export: RECT,
  btn_refresh: RECT,
  btn_theme: RECT,
}

struct CardLayout {
  card_idx: usize,
  card_rect: RECT,
  thumb_rect: RECT,
  active_badge_rect: RECT,
  active_dot_rect: RECT,
  active_text_rect: RECT,
  badge_rect: RECT,
  meta_rect: RECT,
  loc_rect: RECT,
  author_rect: RECT,
  save_btn_rect: RECT,
  reveal_btn_rect: RECT,
}

struct Fonts {
  pill: HFONT,
  badge: HFONT,
  meta: HFONT,
  loc: HFONT,
  author: HFONT,
  empty: HFONT,
}

impl Fonts {
  unsafe fn create(dpi: u32) -> Self {
    let face = to_wide("Segoe UI");
    let make = |pt_px: i32, weight: i32| -> HFONT {
      unsafe {
        CreateFontW(
          -scale_dpi(pt_px, dpi),
          0,
          0,
          0,
          weight,
          0,
          0,
          0,
          DEFAULT_CHARSET,
          OUT_DEFAULT_PRECIS,
          CLIP_DEFAULT_PRECIS,
          CLEARTYPE_QUALITY,
          FF_DONTCARE,
          face.as_ptr(),
        )
      }
    };
    Self {
      pill: make(13, FW_MEDIUM),
      badge: make(11, FW_SEMIBOLD),
      meta: make(12, FW_NORMAL),
      loc: make(13, FW_SEMIBOLD),
      author: make(12, FW_NORMAL),
      empty: make(15, FW_NORMAL),
    }
  }

  unsafe fn destroy(&mut self) {
    unsafe {
      for f in [
        self.pill,
        self.badge,
        self.meta,
        self.loc,
        self.author,
        self.empty,
      ] {
        if !f.is_null() {
          DeleteObject(f);
        }
      }
    }
    self.pill = null_mut();
    self.badge = null_mut();
    self.meta = null_mut();
    self.loc = null_mut();
    self.author = null_mut();
    self.empty = null_mut();
  }
}

struct BackBuffer {
  dc: HDC,
  bmp: HBITMAP,
  old_bmp: *mut std::ffi::c_void,
  width: i32,
  height: i32,
}

impl BackBuffer {
  fn new() -> Self {
    Self {
      dc: null_mut(),
      bmp: null_mut(),
      old_bmp: null_mut(),
      width: 0,
      height: 0,
    }
  }

  unsafe fn ensure(&mut self, window_dc: HDC, w: i32, h: i32) -> bool {
    if w <= 0 || h <= 0 {
      return false;
    }
    if self.width == w && self.height == h && !self.dc.is_null() && !self.bmp.is_null() {
      return true;
    }
    unsafe {
      self.destroy();
      let dc = CreateCompatibleDC(window_dc);
      if dc.is_null() {
        return false;
      }
      let bmi = BITMAPINFO {
        bmi_header: BITMAPINFOHEADER {
          bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
          bi_width: w,
          bi_height: -h,
          bi_planes: 1,
          bi_bit_count: 32,
          bi_compression: BI_RGB,
          bi_size_image: 0,
          bi_x_pels_per_meter: 0,
          bi_y_pels_per_meter: 0,
          bi_clr_used: 0,
          bi_clr_important: 0,
        },
        bmi_colors: [0],
      };
      let mut bits = null_mut();
      let bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
      if bmp.is_null() {
        DeleteDC(dc);
        return false;
      }
      let old_bmp = SelectObject(dc, bmp);
      self.dc = dc;
      self.bmp = bmp;
      self.old_bmp = old_bmp;
      self.width = w;
      self.height = h;
      true
    }
  }

  unsafe fn destroy(&mut self) {
    unsafe {
      if !self.dc.is_null() {
        if !self.old_bmp.is_null() {
          SelectObject(self.dc, self.old_bmp);
        }
        if !self.bmp.is_null() {
          DeleteObject(self.bmp);
        }
        DeleteDC(self.dc);
      }
    }
    self.dc = null_mut();
    self.bmp = null_mut();
    self.old_bmp = null_mut();
    self.width = 0;
    self.height = 0;
  }
}

struct AppState {
  hwnd: HWND,
  dpi: u32,
  client_w: i32,
  client_h: i32,
  theme_mode: ThemeMode,
  system_light: bool,
  filter_mode: FilterMode,
  scanning: bool,
  scan_gen: usize,
  cards: Vec<WallpaperCard>,
  filtered_indices: Vec<usize>,
  card_layouts: Vec<CardLayout>,
  cols: usize,
  content_height: i32,
  scroll_y: i32,
  hover: HitTarget,
  pressed: HitTarget,
  selected_card: Option<usize>,
  tracking_mouse: bool,
  header: HeaderHitRects,
  fonts: Fonts,
  backbuf: BackBuffer,
  toast_msg: Option<String>,
  uxtheme_applied: bool,
}

impl AppState {
  unsafe fn new(hwnd: HWND, theme_mode: ThemeMode, filter_mode: FilterMode) -> Self {
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    let system_light = read_system_apps_use_light_theme();
    let fonts = unsafe { Fonts::create(dpi) };
    Self {
      hwnd,
      dpi,
      client_w: 0,
      client_h: 0,
      theme_mode,
      system_light,
      filter_mode,
      scanning: true,
      scan_gen: 1,
      cards: Vec::new(),
      filtered_indices: Vec::new(),
      card_layouts: Vec::new(),
      cols: 1,
      content_height: 0,
      scroll_y: 0,
      hover: HitTarget::None,
      pressed: HitTarget::None,
      selected_card: None,
      tracking_mouse: false,
      header: HeaderHitRects {
        header_h: scale_dpi(54, dpi),
        filter_all: RECT::default(),
        filter_desktop: RECT::default(),
        filter_lock: RECT::default(),
        btn_export: RECT::default(),
        btn_refresh: RECT::default(),
        btn_theme: RECT::default(),
      },
      fonts,
      backbuf: BackBuffer::new(),
      toast_msg: None,
      uxtheme_applied: false,
    }
  }

  fn palette(&self) -> &'static Palette {
    resolve_palette(self.theme_mode, self.system_light)
  }

  fn s(&self, px: i32) -> i32 {
    scale_dpi(px, self.dpi)
  }

  fn counts(&self) -> (usize, usize, usize) {
    let mut desktop = 0usize;
    let mut lock = 0usize;
    for c in &self.cards {
      match c.meta.source {
        SourceKind::Desktop => desktop += 1,
        SourceKind::LockScreen => lock += 1,
      }
    }
    (self.cards.len(), desktop, lock)
  }

  fn rebuild_filtered(&mut self) {
    self.filtered_indices.clear();
    for (idx, card) in self.cards.iter().enumerate() {
      let matches = match self.filter_mode {
        FilterMode::All => true,
        FilterMode::Desktop => card.meta.source == SourceKind::Desktop,
        FilterMode::LockScreen => card.meta.source == SourceKind::LockScreen,
      };
      if matches {
        self.filtered_indices.push(idx);
      }
    }
    let cards = &self.cards;
    self.filtered_indices
      .sort_by(|&ia, &ib| sort_meta_cmp(&cards[ia].meta, &cards[ib].meta));
    if let Some(sel) = self.selected_card
      && !self.filtered_indices.contains(&sel)
    {
      self.selected_card = None;
    }
    self.relayout();
  }

  fn relayout(&mut self) {
    if self.client_w <= 0 {
      return;
    }
    let header_h = self.s(54);
    self.header.header_h = header_h;

    let mut rect = RECT::default();
    unsafe { GetClientRect(self.hwnd, &mut rect) };
    let w = rect.width();
    let h = rect.height();
    self.client_w = w;
    self.client_h = h;

    // Measure header buttons using a temporary screen-compatible DC
    let hdc = unsafe { CreateCompatibleDC(null_mut()) };
    if !hdc.is_null() {
      self.layout_header(hdc, w, header_h);
      self.layout_cards(hdc, w, header_h);
      unsafe { DeleteDC(hdc) };
    }

    self.clamp_scroll();
    self.sync_scrollbar();
  }

  fn layout_header(&mut self, hdc: HDC, w: i32, header_h: i32) {
    let pad_x = self.s(20);
    let gap = self.s(8);
    let pill_h = self.s(30);
    let top = (header_h - pill_h) / 2;
    let bottom = top + pill_h;
    let pill_pad_x = self.s(13);

    let (all_n, desk_n, lock_n) = self.counts();
    let l_all = format!("All ({all_n})");
    let l_desk = format!("Desktop ({desk_n})");
    let l_lock = format!("Lock Screen ({lock_n})");

    unsafe { SelectObject(hdc, self.fonts.pill) };

    let mut x = pad_x;
    for (label, target) in [
      (&l_all, &mut self.header.filter_all),
      (&l_desk, &mut self.header.filter_desktop),
      (&l_lock, &mut self.header.filter_lock),
    ] {
      let tw = measure_text_w(hdc, label);
      let bw = tw + pill_pad_x * 2;
      *target = RECT {
        left: x,
        top,
        right: x + bw,
        bottom,
      };
      x += bw + gap;
    }

    let r_theme = self.theme_mode.label();
    let r_refresh = "Refresh";
    let r_export = "Export All";

    let mut rx = w - pad_x;
    for (label, target) in [
      (r_theme, &mut self.header.btn_theme),
      (r_refresh, &mut self.header.btn_refresh),
      (r_export, &mut self.header.btn_export),
    ] {
      let tw = measure_text_w(hdc, label);
      let bw = tw + pill_pad_x * 2;
      *target = RECT {
        left: rx - bw,
        top,
        right: rx,
        bottom,
      };
      rx -= bw + gap;
    }
  }

  fn layout_cards(&mut self, hdc: HDC, w: i32, header_h: i32) {
    self.card_layouts.clear();
    if self.filtered_indices.is_empty() {
      self.cols = 1;
      self.content_height = 0;
      return;
    }

    let outer_pad = self.s(22);
    let gap = self.s(18);
    let usable_w = (w - outer_pad * 2).max(self.s(240));
    let target_min_w = self.s(300);
    let cols = ((usable_w + gap) / (target_min_w + gap)).clamp(1, 5) as usize;
    self.cols = cols;

    let total_gaps = gap * (cols as i32 - 1);
    let card_w = ((usable_w - total_gaps) / cols as i32).max(self.s(220));
    let grid_w = card_w * cols as i32 + total_gaps;
    let start_x = (w - grid_w) / 2;

    let card_pad = self.s(8);
    let thumb_w = card_w - card_pad * 2;
    let thumb_h = (thumb_w * 9) / 16;
    let text_x_pad = self.s(12);
    let text_w = (card_w - text_x_pad * 2).max(self.s(120));

    let badge_h = self.s(20);
    let line_gap = self.s(6);
    let bottom_pad = self.s(12);
    let btn_h = self.s(24);
    let btn_gap = self.s(6);
    let btn_margin = self.s(8);

    // Pre-measure each card's text heights, then align row height across all columns in the row.
    struct PreCard {
      card_idx: usize,
      badge_w: i32,
      loc_h: i32,
      author_h: i32,
      total_h: i32,
    }

    let mut pre: Vec<PreCard> = Vec::with_capacity(self.filtered_indices.len());
    for &card_idx in &self.filtered_indices {
      let card = &self.cards[card_idx];
      unsafe { SelectObject(hdc, self.fonts.badge) };
      let badge_w = measure_text_w(hdc, card.meta.source.label()) + self.s(14);

      let mut y_cur = card_pad + thumb_h + self.s(10) + badge_h;
      let loc_h = if card.meta.location.is_empty() {
        0
      } else {
        unsafe { SelectObject(hdc, self.fonts.loc) };
        let max_loc_h = self.s(38);
        let h = measure_wrapped_h(hdc, &card.meta.location, text_w).min(max_loc_h);
        y_cur += line_gap + h;
        h
      };

      let author_h = if card.meta.author.is_empty() {
        0
      } else {
        unsafe { SelectObject(hdc, self.fonts.author) };
        let max_auth_h = self.s(34);
        let h = measure_wrapped_h(hdc, &card.meta.author, text_w).min(max_auth_h);
        y_cur += self.s(4) + h;
        h
      };

      let total_h = y_cur + bottom_pad;
      pre.push(PreCard {
        card_idx,
        badge_w,
        loc_h,
        author_h,
        total_h,
      });
    }

    unsafe { SelectObject(hdc, self.fonts.badge) };
    let save_w = measure_text_w(hdc, "Save") + self.s(16);
    let reveal_w = measure_text_w(hdc, "Reveal") + self.s(16);
    let active_text_w = measure_text_w(hdc, "Active");
    let active_h = self.s(22);
    let active_pad_l = self.s(8);
    let active_pad_r = self.s(9);
    let active_dot_d = self.s(6).max(4);
    let active_dot_gap = self.s(5);
    let active_w = active_pad_l + active_dot_d + active_dot_gap + active_text_w + active_pad_r;

    let mut y = header_h + outer_pad;
    let mut row_start = 0usize;
    while row_start < pre.len() {
      let row_end = (row_start + cols).min(pre.len());
      let row_h = pre[row_start..row_end]
        .iter()
        .map(|p| p.total_h)
        .max()
        .unwrap_or(0);

      for (col_idx, item) in pre[row_start..row_end].iter().enumerate() {
        let x = start_x + col_idx as i32 * (card_w + gap);
        let card_rect = RECT {
          left: x,
          top: y,
          right: x + card_w,
          bottom: y + row_h,
        };
        let thumb_rect = RECT {
          left: x + card_pad,
          top: y + card_pad,
          right: x + card_pad + thumb_w,
          bottom: y + card_pad + thumb_h,
        };

        let meta_top = thumb_rect.bottom + self.s(10);
        let badge_rect = RECT {
          left: x + text_x_pad,
          top: meta_top,
          right: x + text_x_pad + item.badge_w,
          bottom: meta_top + badge_h,
        };
        let meta_rect = RECT {
          left: badge_rect.right + self.s(8),
          top: meta_top,
          right: x + card_w - text_x_pad,
          bottom: meta_top + badge_h,
        };

        let mut text_y = meta_top + badge_h;
        let loc_rect = if item.loc_h > 0 {
          text_y += line_gap;
          let r = RECT {
            left: x + text_x_pad,
            top: text_y,
            right: x + card_w - text_x_pad,
            bottom: text_y + item.loc_h,
          };
          text_y += item.loc_h;
          r
        } else {
          RECT::default()
        };

        let author_rect = if item.author_h > 0 {
          text_y += self.s(4);
          RECT {
            left: x + text_x_pad,
            top: text_y,
            right: x + card_w - text_x_pad,
            bottom: text_y + item.author_h,
          }
        } else {
          RECT::default()
        };

        let active_badge_rect = RECT {
          left: thumb_rect.left + btn_margin,
          top: thumb_rect.top + btn_margin,
          right: thumb_rect.left + btn_margin + active_w,
          bottom: thumb_rect.top + btn_margin + active_h,
        };
        let dot_top = active_badge_rect.top + (active_h - active_dot_d) / 2;
        let active_dot_rect = RECT {
          left: active_badge_rect.left + active_pad_l,
          top: dot_top,
          right: active_badge_rect.left + active_pad_l + active_dot_d,
          bottom: dot_top + active_dot_d,
        };
        let active_text_rect = RECT {
          left: active_dot_rect.right + active_dot_gap,
          top: active_badge_rect.top,
          right: active_badge_rect.right - active_pad_r,
          bottom: active_badge_rect.bottom,
        };

        let reveal_btn_rect = RECT {
          left: thumb_rect.right - btn_margin - reveal_w,
          top: thumb_rect.bottom - btn_margin - btn_h,
          right: thumb_rect.right - btn_margin,
          bottom: thumb_rect.bottom - btn_margin,
        };
        let save_btn_rect = RECT {
          left: reveal_btn_rect.left - btn_gap - save_w,
          top: reveal_btn_rect.top,
          right: reveal_btn_rect.left - btn_gap,
          bottom: reveal_btn_rect.bottom,
        };

        self.card_layouts.push(CardLayout {
          card_idx: item.card_idx,
          card_rect,
          thumb_rect,
          active_badge_rect,
          active_dot_rect,
          active_text_rect,
          badge_rect,
          meta_rect,
          loc_rect,
          author_rect,
          save_btn_rect,
          reveal_btn_rect,
        });
      }

      y += row_h + gap;
      row_start = row_end;
    }

    self.content_height = (y - gap + outer_pad) - header_h;
  }

  fn viewport_h(&self) -> i32 {
    (self.client_h - self.header.header_h).max(1)
  }

  fn max_scroll(&self) -> i32 {
    (self.content_height - self.viewport_h()).max(0)
  }

  fn clamp_scroll(&mut self) {
    self.scroll_y = self.scroll_y.clamp(0, self.max_scroll());
  }

  fn sync_scrollbar(&self) {
    let vh = self.viewport_h();
    let max_val = self.content_height.max(1) - 1;
    let si = SCROLLINFO {
      cb_size: std::mem::size_of::<SCROLLINFO>() as u32,
      f_mask: SIF_RANGE | SIF_PAGE | SIF_POS,
      n_min: 0,
      n_max: if self.content_height > vh { max_val } else { 0 },
      n_page: vh as u32,
      n_pos: self.scroll_y,
      n_track_pos: 0,
    };
    unsafe { SetScrollInfo(self.hwnd, SB_VERT, &si, 1) };
  }

  fn scroll_to(&mut self, y: i32) {
    let old = self.scroll_y;
    self.scroll_y = y.clamp(0, self.max_scroll());
    if self.scroll_y != old {
      self.sync_scrollbar();
      self.invalidate();
    }
  }

  fn invalidate(&self) {
    unsafe { InvalidateRect(self.hwnd, null(), 0) };
  }

  fn hit_test(&self, x: i32, y: i32) -> HitTarget {
    if y < self.header.header_h {
      if self.header.filter_all.contains(x, y) {
        return HitTarget::FilterAll;
      }
      if self.header.filter_desktop.contains(x, y) {
        return HitTarget::FilterDesktop;
      }
      if self.header.filter_lock.contains(x, y) {
        return HitTarget::FilterLockScreen;
      }
      if self.header.btn_export.contains(x, y) {
        return HitTarget::BtnExportAll;
      }
      if self.header.btn_refresh.contains(x, y) {
        return HitTarget::BtnRefresh;
      }
      if self.header.btn_theme.contains(x, y) {
        return HitTarget::BtnTheme;
      }
      return HitTarget::None;
    }

    let cy = y + self.scroll_y;
    for layout in &self.card_layouts {
      if layout.card_rect.contains(x, cy) {
        let hovered_this = matches!(
          self.hover,
          HitTarget::Card(i) | HitTarget::CardSaveBtn(i) | HitTarget::CardRevealBtn(i) if i == layout.card_idx
        );
        if hovered_this {
          if layout.save_btn_rect.contains(x, cy) {
            return HitTarget::CardSaveBtn(layout.card_idx);
          }
          if layout.reveal_btn_rect.contains(x, cy) {
            return HitTarget::CardRevealBtn(layout.card_idx);
          }
        }
        return HitTarget::Card(layout.card_idx);
      }
    }
    HitTarget::None
  }

  fn show_toast(&mut self, msg: impl Into<String>) {
    self.toast_msg = Some(msg.into());
    unsafe {
      KillTimer(self.hwnd, TIMER_TOAST_CLEAR);
      SetTimer(self.hwnd, TIMER_TOAST_CLEAR, 3000, null());
    }
    self.invalidate();
  }

  fn apply_theme_to_window(&mut self) {
    let dark = self.palette().is_dark;
    apply_dwm_dark_titlebar(self.hwnd, dark);
    if self.uxtheme_applied {
      apply_preferred_app_dark_mode(self.hwnd, dark);
    }
    self.invalidate();
  }

  fn start_refresh(&mut self) {
    self.scan_gen = self.scan_gen.wrapping_add(1);
    self.scanning = true;
    self.cards.clear();
    self.filtered_indices.clear();
    self.card_layouts.clear();
    self.selected_card = None;
    self.hover = HitTarget::None;
    self.scroll_y = 0;
    self.relayout();
    self.invalidate();
    spawn_scan(self.hwnd, self.scan_gen);
  }

  fn paint(&mut self) {
    let mut ps: PAINTSTRUCT = unsafe { std::mem::zeroed() };
    let wnd_dc = unsafe { BeginPaint(self.hwnd, &mut ps) };
    if wnd_dc.is_null() {
      return;
    }

    let mut rc = RECT::default();
    unsafe { GetClientRect(self.hwnd, &mut rc) };
    let w = rc.width();
    let h = rc.height();

    if unsafe { self.backbuf.ensure(wnd_dc, w, h) } {
      let dc = self.backbuf.dc;
      let pal = self.palette();

      unsafe {
        SetBkMode(dc, TRANSPARENT);
        SelectObject(dc, GetStockObject(DC_BRUSH));
        SelectObject(dc, GetStockObject(DC_PEN));
      }

      // Clear canvas
      fill_rect(dc, 0, 0, w, h, pal.bg_canvas);

      // Draw cards below header
      if self.card_layouts.is_empty() {
        self.paint_empty_state(dc, w, h, pal);
      } else {
        self.paint_cards(dc, pal);
      }

      // Draw fixed header on top
      self.paint_header(dc, w, pal);

      unsafe {
        BitBlt(wnd_dc, 0, 0, w, h, dc, 0, 0, SRCCOPY);
      }
    }

    unsafe { EndPaint(self.hwnd, &ps) };
  }

  fn paint_empty_state(&self, dc: HDC, w: i32, h: i32, pal: &Palette) {
    let msg = if self.scanning {
      "Scanning Windows Spotlight wallpapers..."
    } else if self.cards.is_empty() {
      "No 16:9 Windows Spotlight wallpapers found."
    } else {
      "No wallpapers match this filter."
    };

    let mut r = RECT {
      left: self.s(32),
      top: self.header.header_h,
      right: w - self.s(32),
      bottom: h,
    };
    unsafe {
      SelectObject(dc, self.fonts.empty);
      SetTextColor(dc, pal.text_secondary);
      DrawTextW(
        dc,
        to_wide(msg).as_ptr(),
        -1,
        &mut r,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
      );
    }
  }

  fn paint_header(&self, dc: HDC, w: i32, pal: &Palette) {
    let hh = self.header.header_h;
    fill_rect(dc, 0, 0, w, hh - 1, pal.bg_header);
    fill_rect(dc, 0, hh - 1, w, hh, pal.border_header);

    let (all_n, desk_n, lock_n) = self.counts();
    let l_all = format!("All ({all_n})");
    let l_desk = format!("Desktop ({desk_n})");
    let l_lock = format!("Lock Screen ({lock_n})");

    unsafe { SelectObject(dc, self.fonts.pill) };
    let r = self.s(6);

    self.draw_pill(
      dc,
      self.header.filter_all,
      &l_all,
      self.filter_mode == FilterMode::All,
      self.hover == HitTarget::FilterAll,
      r,
      pal,
    );
    self.draw_pill(
      dc,
      self.header.filter_desktop,
      &l_desk,
      self.filter_mode == FilterMode::Desktop,
      self.hover == HitTarget::FilterDesktop,
      r,
      pal,
    );
    self.draw_pill(
      dc,
      self.header.filter_lock,
      &l_lock,
      self.filter_mode == FilterMode::LockScreen,
      self.hover == HitTarget::FilterLockScreen,
      r,
      pal,
    );

    // Optional toast / scanning status between left and right groups if there is enough horizontal room
    let status_text = if let Some(msg) = &self.toast_msg {
      Some(msg.as_str())
    } else if self.scanning {
      Some("Scanning...")
    } else {
      None
    };

    if let Some(txt) = status_text {
      let left_edge = self.header.filter_lock.right + self.s(14);
      let right_edge = self.header.btn_export.left - self.s(14);
      if right_edge - left_edge > self.s(80) {
        let mut sr = RECT {
          left: left_edge,
          top: 0,
          right: right_edge,
          bottom: hh - 1,
        };
        unsafe {
          SetTextColor(dc, pal.text_muted);
          DrawTextW(
            dc,
            to_wide(txt).as_ptr(),
            -1,
            &mut sr,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
          );
        }
      }
    }

    // Right action pills (draw only if they don't overlap left filter pills)
    let min_right_x = self.header.filter_lock.right + self.s(10);
    if self.header.btn_export.left >= min_right_x {
      self.draw_pill(
        dc,
        self.header.btn_export,
        "Export All",
        false,
        self.hover == HitTarget::BtnExportAll,
        r,
        pal,
      );
    }
    if self.header.btn_refresh.left >= min_right_x {
      self.draw_pill(
        dc,
        self.header.btn_refresh,
        "Refresh",
        false,
        self.hover == HitTarget::BtnRefresh,
        r,
        pal,
      );
    }
    self.draw_pill(
      dc,
      self.header.btn_theme,
      self.theme_mode.label(),
      false,
      self.hover == HitTarget::BtnTheme,
      r,
      pal,
    );
  }

  fn draw_pill(
    &self,
    dc: HDC,
    rect: RECT,
    label: &str,
    active: bool,
    hovered: bool,
    radius: i32,
    pal: &Palette,
  ) {
    let bg = if active {
      pal.bg_pill_active
    } else if hovered {
      pal.bg_pill_hover
    } else {
      pal.bg_pill
    };
    let fg = if active {
      pal.text_pill_active
    } else {
      pal.text_primary
    };

    unsafe {
      SelectObject(dc, GetStockObject(NULL_PEN));
      SelectObject(dc, GetStockObject(DC_BRUSH));
      SetDCBrushColor(dc, bg);
      RoundRect(dc, rect.left, rect.top, rect.right, rect.bottom, radius * 2, radius * 2);

      SetTextColor(dc, fg);
      let mut tr = rect;
      DrawTextW(
        dc,
        to_wide(label).as_ptr(),
        -1,
        &mut tr,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
      );
    }
  }

  fn paint_cards(&self, dc: HDC, pal: &Palette) {
    let hh = self.header.header_h;
    let ch = self.client_h;
    let radius = self.s(8);

    unsafe {
      SetStretchBltMode(dc, HALFTONE);
    }

    for layout in &self.card_layouts {
      let mut cr = layout.card_rect;
      cr.top -= self.scroll_y;
      cr.bottom -= self.scroll_y;
      if cr.bottom <= hh || cr.top >= ch {
        continue;
      }

      let idx = layout.card_idx;
      let card = &self.cards[idx];
      let is_selected = self.selected_card == Some(idx);
      let is_hovered = matches!(
        self.hover,
        HitTarget::Card(i) | HitTarget::CardSaveBtn(i) | HitTarget::CardRevealBtn(i) if i == idx
      );

      let bg = if is_hovered {
        pal.bg_card_hover
      } else {
        pal.bg_card
      };
      let border = if is_selected {
        pal.border_card_selected
      } else if is_hovered {
        pal.border_card_hover
      } else if card.meta.is_active {
        pal.border_card_active
      } else {
        pal.border_card
      };

      unsafe {
        SelectObject(dc, GetStockObject(DC_PEN));
        SelectObject(dc, GetStockObject(DC_BRUSH));
        SetDCPenColor(dc, border);
        SetDCBrushColor(dc, bg);
        RoundRect(dc, cr.left, cr.top, cr.right, cr.bottom, radius * 2, radius * 2);
        if is_selected {
          SelectObject(dc, GetStockObject(NULL_BRUSH));
          RoundRect(
            dc,
            cr.left + 1,
            cr.top + 1,
            cr.right - 1,
            cr.bottom - 1,
            radius * 2,
            radius * 2,
          );
          SelectObject(dc, GetStockObject(DC_BRUSH));
        }
      }

      // Thumbnail
      let mut tr = layout.thumb_rect;
      tr.top -= self.scroll_y;
      tr.bottom -= self.scroll_y;
      let bmi = BITMAPINFO {
        bmi_header: BITMAPINFOHEADER {
          bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
          bi_width: card.thumb_width as i32,
          bi_height: -(card.thumb_height as i32),
          bi_planes: 1,
          bi_bit_count: 32,
          bi_compression: BI_RGB,
          bi_size_image: 0,
          bi_x_pels_per_meter: 0,
          bi_y_pels_per_meter: 0,
          bi_clr_used: 0,
          bi_clr_important: 0,
        },
        bmi_colors: [0],
      };

      if card.bgra_pixels.is_empty() {
        fill_rect(dc, tr.left, tr.top, tr.right, tr.bottom, pal.thumb_placeholder);
      } else {
        unsafe {
          StretchDIBits(
            dc,
            tr.left,
            tr.top,
            tr.width(),
            tr.height(),
            0,
            0,
            card.thumb_width as i32,
            card.thumb_height as i32,
            card.bgra_pixels.as_ptr().cast(),
            &bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
          );
        }
      }

      // Active status pill inside thumbnail top-left
      if card.meta.is_active {
        let abr_rad = self.s(5);
        let mut abr = layout.active_badge_rect;
        abr.top -= self.scroll_y;
        abr.bottom -= self.scroll_y;
        let mut adr = layout.active_dot_rect;
        adr.top -= self.scroll_y;
        adr.bottom -= self.scroll_y;
        let mut atr = layout.active_text_rect;
        atr.top -= self.scroll_y;
        atr.bottom -= self.scroll_y;
        unsafe {
          SelectObject(dc, GetStockObject(DC_PEN));
          SelectObject(dc, GetStockObject(DC_BRUSH));
          SetDCPenColor(dc, pal.badge_active_border);
          SetDCBrushColor(dc, pal.badge_active_bg);
          RoundRect(dc, abr.left, abr.top, abr.right, abr.bottom, abr_rad * 2, abr_rad * 2);

          SelectObject(dc, GetStockObject(NULL_PEN));
          SetDCBrushColor(dc, pal.badge_active_dot);
          Ellipse(dc, adr.left, adr.top, adr.right + 1, adr.bottom + 1);

          SelectObject(dc, self.fonts.badge);
          SetTextColor(dc, pal.badge_active_fg);
          DrawTextW(
            dc,
            to_wide("Active").as_ptr(),
            -1,
            &mut atr,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
          );
        }
      }

      // Hover quick-action buttons inside thumbnail bottom-right
      if is_hovered {
        let btn_r = self.s(5);
        unsafe { SelectObject(dc, self.fonts.badge) };
        let mut sr = layout.save_btn_rect;
        sr.top -= self.scroll_y;
        sr.bottom -= self.scroll_y;
        self.draw_overlay_btn(
          dc,
          sr,
          "Save",
          self.hover == HitTarget::CardSaveBtn(idx),
          btn_r,
          pal,
        );

        let mut rr = layout.reveal_btn_rect;
        rr.top -= self.scroll_y;
        rr.bottom -= self.scroll_y;
        self.draw_overlay_btn(
          dc,
          rr,
          "Reveal",
          self.hover == HitTarget::CardRevealBtn(idx),
          btn_r,
          pal,
        );
      }

      // Source badge
      let mut br = layout.badge_rect;
      br.top -= self.scroll_y;
      br.bottom -= self.scroll_y;
      let (badge_bg, badge_fg) = match card.meta.source {
        SourceKind::Desktop => (pal.badge_desktop_bg, pal.badge_desktop_fg),
        SourceKind::LockScreen => (pal.badge_lock_bg, pal.badge_lock_fg),
      };
      let br_rad = self.s(4);
      unsafe {
        SelectObject(dc, GetStockObject(NULL_PEN));
        SetDCBrushColor(dc, badge_bg);
        RoundRect(dc, br.left, br.top, br.right, br.bottom, br_rad * 2, br_rad * 2);
        SelectObject(dc, self.fonts.badge);
        SetTextColor(dc, badge_fg);
        let mut btr = br;
        DrawTextW(
          dc,
          to_wide(card.meta.source.label()).as_ptr(),
          -1,
          &mut btr,
          DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
      }

      // Resolution and date
      let mut mr = layout.meta_rect;
      mr.top -= self.scroll_y;
      mr.bottom -= self.scroll_y;
      let meta_str = if card.meta.date_str.is_empty() {
        format!("{} x {}", card.orig_width, card.orig_height)
      } else {
        format!("{} x {}  |  {}", card.orig_width, card.orig_height, card.meta.date_str)
      };
      unsafe {
        SelectObject(dc, self.fonts.meta);
        SetTextColor(dc, pal.text_secondary);
        DrawTextW(
          dc,
          to_wide(&meta_str).as_ptr(),
          -1,
          &mut mr,
          DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
        );
      }

      // Location title
      if !card.meta.location.is_empty() && layout.loc_rect.height() > 0 {
        let mut lr = layout.loc_rect;
        lr.top -= self.scroll_y;
        lr.bottom -= self.scroll_y;
        unsafe {
          SelectObject(dc, self.fonts.loc);
          SetTextColor(dc, pal.text_primary);
          DrawTextW(
            dc,
            to_wide(&card.meta.location).as_ptr(),
            -1,
            &mut lr,
            DT_LEFT | DT_WORDBREAK | DT_WORD_ELLIPSIS | DT_NOPREFIX,
          );
        }
      }

      // Author / copyright
      if !card.meta.author.is_empty() && layout.author_rect.height() > 0 {
        let mut ar = layout.author_rect;
        ar.top -= self.scroll_y;
        ar.bottom -= self.scroll_y;
        unsafe {
          SelectObject(dc, self.fonts.author);
          SetTextColor(dc, pal.text_muted);
          DrawTextW(
            dc,
            to_wide(&card.meta.author).as_ptr(),
            -1,
            &mut ar,
            DT_LEFT | DT_WORDBREAK | DT_WORD_ELLIPSIS | DT_NOPREFIX,
          );
        }
      }
    }
  }

  fn draw_overlay_btn(
    &self,
    dc: HDC,
    rect: RECT,
    label: &str,
    hovered: bool,
    radius: i32,
    pal: &Palette,
  ) {
    let bg = if hovered {
      pal.overlay_btn_hover
    } else {
      pal.overlay_btn_bg
    };
    unsafe {
      SelectObject(dc, GetStockObject(DC_PEN));
      SelectObject(dc, GetStockObject(DC_BRUSH));
      SetDCPenColor(dc, pal.overlay_btn_border);
      SetDCBrushColor(dc, bg);
      RoundRect(dc, rect.left, rect.top, rect.right, rect.bottom, radius * 2, radius * 2);
      SetTextColor(dc, pal.overlay_btn_fg);
      let mut tr = rect;
      DrawTextW(
        dc,
        to_wide(label).as_ptr(),
        -1,
        &mut tr,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
      );
    }
  }

  fn open_card_in_viewer(&mut self, card_idx: usize) {
    let Some(card) = self.cards.get(card_idx) else {
      return;
    };
    let src_path = Path::new(&card.meta.path);
    let has_ext = src_path.extension().and_then(|e| e.to_str()).is_some();

    if has_ext {
      shell_execute_open(self.hwnd, "open", &card.meta.path, None);
      return;
    }

    // Spotlight assets have no file extension; stage a .jpg copy in %TEMP%\SpotlightGallery so
    // Windows opens the default image viewer cleanly instead of showing an "Open with" prompt.
    let Some(temp_base) = get_env_string("TEMP").or_else(|| get_env_string("TMP")) else {
      shell_execute_open(self.hwnd, "open", &card.meta.path, None);
      return;
    };

    let cache_dir = Path::new(&temp_base).join("SpotlightGallery");
    if std::fs::create_dir_all(&cache_dir).is_err() {
      shell_execute_open(self.hwnd, "open", &card.meta.path, None);
      return;
    }

    let stem = src_path
      .file_name()
      .and_then(|n| n.to_str())
      .unwrap_or("spotlight");
    let dst = cache_dir.join(format!("{stem}.jpg"));
    let dst_str = dst.to_string_lossy().into_owned();
    let need_copy = match (std::fs::metadata(src_path), std::fs::metadata(&dst)) {
      (Ok(sm), Ok(dm)) => sm.len() != dm.len(),
      _ => true,
    };
    if need_copy {
      let w_src = to_wide(&card.meta.path);
      let w_dst = to_wide(&dst_str);
      unsafe { CopyFileW(w_src.as_ptr(), w_dst.as_ptr(), 0) };
    }
    shell_execute_open(self.hwnd, "open", &dst_str, None);
  }

  fn save_card_as(&mut self, card_idx: usize) {
    let Some(card) = self.cards.get(card_idx) else {
      return;
    };
    let suggested = suggested_jpg_filename(card);
    if let Some(dst) = save_file_dialog(self.hwnd, &suggested, "Save Wallpaper As...") {
      let w_src = to_wide(&card.meta.path);
      let w_dst = to_wide(&dst);
      let ok = unsafe { CopyFileW(w_src.as_ptr(), w_dst.as_ptr(), 0) } != 0;
      if ok {
        let name = Path::new(&dst)
          .file_name()
          .and_then(|n| n.to_str())
          .unwrap_or("wallpaper");
        self.show_toast(format!("Saved {name}"));
      } else {
        unsafe {
          MessageBoxW(
            self.hwnd,
            to_wide("Failed to save wallpaper file.").as_ptr(),
            to_wide("SpotlightGallery").as_ptr(),
            MB_OK | MB_ICONERROR,
          );
        }
      }
    }
  }

  fn export_all_filtered(&mut self) {
    if self.filtered_indices.is_empty() {
      self.show_toast("No wallpapers to export");
      return;
    }
    let Some(folder) = pick_folder_dialog(self.hwnd, "Choose folder to export wallpapers") else {
      return;
    };

    let dir = Path::new(&folder);
    let mut used: HashSet<String> = HashSet::new();
    let mut saved_count = 0usize;

    for &idx in &self.filtered_indices {
      let card = &self.cards[idx];
      let base = suggested_stem(card);
      let mut candidate = format!("{base}.jpg");
      let mut suffix = 2usize;
      while used.contains(&candidate.to_lowercase()) || dir.join(&candidate).exists() {
        candidate = format!("{base}_{suffix}.jpg");
        suffix += 1;
      }
      used.insert(candidate.to_lowercase());
      let dst = dir.join(&candidate);
      let w_src = to_wide(&card.meta.path);
      let w_dst = to_wide(&dst.to_string_lossy());
      if unsafe { CopyFileW(w_src.as_ptr(), w_dst.as_ptr(), 0) } != 0 {
        saved_count += 1;
      }
    }

    self.show_toast(format!("Exported {saved_count} wallpapers"));
  }

  fn reveal_card(&self, card_idx: usize) {
    let Some(card) = self.cards.get(card_idx) else {
      return;
    };
    let param = format!("/select,\"{}\"", card.meta.path);
    shell_execute_open(self.hwnd, "open", "explorer.exe", Some(&param));
  }

  fn open_card_in_registry(&mut self, card_idx: usize) {
    let Some(card) = self.cards.get(card_idx) else {
      return;
    };
    let Some(reg_key) = card.meta.registry_key.as_deref() else {
      self.show_toast("No registry entry for this item");
      return;
    };
    let last_key = format!("Computer\\{reg_key}");
    if !write_registry_sz(
      "Software\\Microsoft\\Windows\\CurrentVersion\\Applets\\Regedit",
      "LastKey",
      &last_key,
    ) {
      self.show_toast("Failed to update Registry Editor path");
      return;
    }
    if shell_execute_open(self.hwnd, "open", "regedit.exe", Some("-m")) <= 32 {
      self.show_toast("Failed to open Registry Editor");
    }
  }

  fn copy_card_info(&mut self, card_idx: usize) {
    let Some(card) = self.cards.get(card_idx) else {
      return;
    };
    let mut lines = Vec::new();
    let status = if card.meta.is_active { " (Active)" } else { "" };
    lines.push(format!(
      "{}{} | {}x{} | {}",
      card.meta.source.label(),
      status,
      card.orig_width,
      card.orig_height,
      card.meta.date_str
    ));
    if !card.meta.location.is_empty() {
      lines.push(card.meta.location.clone());
    }
    if !card.meta.author.is_empty() {
      lines.push(card.meta.author.clone());
    }
    lines.push(card.meta.path.clone());
    if copy_text_to_clipboard(self.hwnd, &lines.join("\r\n")) {
      self.show_toast("Copied details to clipboard");
    }
  }

  fn show_card_context_menu(&mut self, card_idx: usize, screen_x: i32, screen_y: i32) {
    if !self.uxtheme_applied {
      self.uxtheme_applied = true;
      apply_preferred_app_dark_mode(self.hwnd, self.palette().is_dark);
    }

    let menu = unsafe { CreatePopupMenu() };
    if menu.is_null() {
      return;
    }

    let has_reg = self
      .cards
      .get(card_idx)
      .is_some_and(|c| c.meta.registry_key.is_some());

    unsafe {
      AppendMenuW(menu, MF_STRING, MENU_CMD_OPEN as usize, to_wide("Open in Viewer").as_ptr());
      AppendMenuW(menu, MF_STRING, MENU_CMD_SAVE_AS as usize, to_wide("Save As...").as_ptr());
      AppendMenuW(
        menu,
        MF_STRING,
        MENU_CMD_REVEAL as usize,
        to_wide("Open File Location").as_ptr(),
      );
      AppendMenuW(
        menu,
        MF_STRING | if has_reg { 0 } else { MF_GRAYED },
        MENU_CMD_OPEN_REGISTRY as usize,
        to_wide("Open in Registry").as_ptr(),
      );
      AppendMenuW(menu, MF_SEPARATOR, 0, null());
      AppendMenuW(
        menu,
        MF_STRING,
        MENU_CMD_COPY_INFO as usize,
        to_wide("Copy Details").as_ptr(),
      );

      let cmd = TrackPopupMenuEx(
        menu,
        TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
        screen_x,
        screen_y,
        self.hwnd,
        null(),
      ) as u32;
      DestroyMenu(menu);

      match cmd {
        MENU_CMD_OPEN => self.open_card_in_viewer(card_idx),
        MENU_CMD_SAVE_AS => self.save_card_as(card_idx),
        MENU_CMD_REVEAL => self.reveal_card(card_idx),
        MENU_CMD_OPEN_REGISTRY => self.open_card_in_registry(card_idx),
        MENU_CMD_COPY_INFO => self.copy_card_info(card_idx),
        _ => {}
      }
    }
  }

  fn execute_hit(&mut self, target: HitTarget) {
    match target {
      HitTarget::FilterAll => {
        if self.filter_mode != FilterMode::All {
          self.filter_mode = FilterMode::All;
          self.scroll_y = 0;
          self.rebuild_filtered();
          self.invalidate();
        }
      }
      HitTarget::FilterDesktop => {
        if self.filter_mode != FilterMode::Desktop {
          self.filter_mode = FilterMode::Desktop;
          self.scroll_y = 0;
          self.rebuild_filtered();
          self.invalidate();
        }
      }
      HitTarget::FilterLockScreen => {
        if self.filter_mode != FilterMode::LockScreen {
          self.filter_mode = FilterMode::LockScreen;
          self.scroll_y = 0;
          self.rebuild_filtered();
          self.invalidate();
        }
      }
      HitTarget::BtnExportAll => self.export_all_filtered(),
      HitTarget::BtnRefresh => self.start_refresh(),
      HitTarget::BtnTheme => {
        self.theme_mode = self.theme_mode.next();
        self.relayout();
        self.apply_theme_to_window();
      }
      HitTarget::CardSaveBtn(idx) => self.save_card_as(idx),
      HitTarget::CardRevealBtn(idx) => self.reveal_card(idx),
      HitTarget::Card(idx) => {
        self.selected_card = Some(idx);
        self.invalidate();
      }
      HitTarget::None => {}
    }
  }
}

fn suggested_stem(card: &WallpaperCard) -> String {
  if !card.meta.location.is_empty() {
    let cleaned: String = card
      .meta
      .location
      .chars()
      .map(|c| match c {
        '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
        c if c.is_control() => ' ',
        _ => c,
      })
      .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if !trimmed.is_empty() {
      return trimmed.chars().take(64).collect();
    }
  }
  Path::new(&card.meta.path)
    .file_stem()
    .and_then(|s| s.to_str())
    .unwrap_or("spotlight_wallpaper")
    .to_string()
}

fn suggested_jpg_filename(card: &WallpaperCard) -> String {
  format!("{}.jpg", suggested_stem(card))
}

fn fill_rect(dc: HDC, left: i32, top: i32, right: i32, bottom: i32, color: u32) {
  unsafe {
    SelectObject(dc, GetStockObject(NULL_PEN));
    SelectObject(dc, GetStockObject(DC_BRUSH));
    SetDCBrushColor(dc, color);
    crate::win32::Rectangle(dc, left, top, right + 1, bottom + 1);
  }
}

fn measure_text_w(dc: HDC, text: &str) -> i32 {
  let w = to_wide(text);
  let char_len = w.len().saturating_sub(1) as i32;
  let mut sz = SIZE::default();
  unsafe {
    GetTextExtentPoint32W(dc, w.as_ptr(), char_len, &mut sz);
  }
  sz.cx
}

fn measure_wrapped_h(dc: HDC, text: &str, width: i32) -> i32 {
  let mut r = RECT {
    left: 0,
    top: 0,
    right: width,
    bottom: 0,
  };
  unsafe {
    DrawTextW(
      dc,
      to_wide(text).as_ptr(),
      -1,
      &mut r,
      DT_LEFT | DT_WORDBREAK | DT_CALCRECT | DT_NOPREFIX,
    );
  }
  r.height()
}

pub fn run_app() -> i32 {
  let settings = load_settings();

  unsafe {
    let h_instance: HINSTANCE = GetModuleHandleW(null());
    let class_name = to_wide("SpotlightGalleryWndClass");
    let app_icon = LoadIconW(h_instance, make_int_resource(1));
    let cursor = LoadCursorW(null_mut(), IDC_ARROW as *const u16);

    let wc = WNDCLASSEXW {
      cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
      style: 0x0001 | 0x0002 | 0x0008, // CS_VREDRAW | CS_HREDRAW | CS_DBLCLKS
      lpfn_wnd_proc: Some(wnd_proc),
      cb_cls_extra: 0,
      cb_wnd_extra: 0,
      h_instance,
      h_icon: app_icon,
      h_cursor: cursor,
      hbr_background: null_mut(),
      lpsz_menu_name: null(),
      lpsz_class_name: class_name.as_ptr(),
      h_icon_sm: app_icon,
    };

    if RegisterClassExW(&wc) == 0 {
      return 1;
    }

    let state = Box::new(AppState::new(null_mut(), settings.theme_mode, settings.filter_mode));
    let state_ptr = Box::into_raw(state);

    let title = to_wide("SpotlightGallery");
    let hwnd = CreateWindowExW(
      0,
      class_name.as_ptr(),
      title.as_ptr(),
      WS_OVERLAPPEDWINDOW | WS_VSCROLL | WS_CLIPCHILDREN,
      CW_USEDEFAULT,
      CW_USEDEFAULT,
      1260,
      780,
      null_mut(),
      null_mut(),
      h_instance,
      state_ptr.cast(),
    );
    if hwnd.is_null() {
      drop(Box::from_raw(state_ptr));
      return 1;
    }

    // Disable DWM open/maximize/close zoom animations before ShowWindow / SetWindowPlacement.
    let disable_anim: i32 = 1;
    let _ = DwmSetWindowAttribute(
      hwnd,
      DWMWA_TRANSITIONS_FORCEDISABLED,
      (&disable_anim as *const i32).cast(),
      std::mem::size_of::<i32>() as u32,
    );

    let st = &mut *state_ptr;
    apply_dwm_dark_titlebar(hwnd, st.palette().is_dark);

    if let Some(wp) = settings.placement {
      SetWindowPlacement(hwnd, &wp);
      if wp.show_cmd == SW_SHOWNORMAL as u32 {
        ShowWindow(hwnd, SW_SHOWNORMAL);
      }
    } else {
      // Scale default size cleanly to current monitor DPI and center on primary screen.
      let dpi = GetDpiForWindow(hwnd).max(96);
      let scr_w = GetSystemMetrics(0);
      let scr_h = GetSystemMetrics(1);
      let def_w = scale_dpi(1260, dpi).min((scr_w - scale_dpi(80, dpi)).max(640));
      let def_h = scale_dpi(780, dpi).min((scr_h - scale_dpi(80, dpi)).max(480));
      let x = ((scr_w - def_w) / 2).max(0);
      let y = ((scr_h - def_h) / 2).max(0);
      SetWindowPos(hwnd, null_mut(), x, y, def_w, def_h, SWP_NOZORDER | SWP_NOACTIVATE);
      ShowWindow(hwnd, SW_SHOWNORMAL);
    }

    UpdateWindow(hwnd);
    PostMessageW(hwnd, WM_APP_START_SCAN, 0, 0);

    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
      TranslateMessage(&msg);
      DispatchMessageW(&msg);
    }
    msg.w_param as i32
  }
}

unsafe fn get_state<'a>(hwnd: HWND) -> Option<&'a mut AppState> {
  // GWLP_USERDATA = -21
  #[cfg(target_pointer_width = "64")]
  {
    unsafe extern "system" {
      fn GetWindowLongPtrW(hwnd: HWND, n_index: i32) -> isize;
    }
    let ptr = unsafe { GetWindowLongPtrW(hwnd, -21) } as *mut AppState;
    if ptr.is_null() {
      None
    } else {
      Some(unsafe { &mut *ptr })
    }
  }
}

unsafe fn set_state_ptr(hwnd: HWND, ptr: isize) {
  unsafe extern "system" {
    fn SetWindowLongPtrW(hwnd: HWND, n_index: i32, dw_new_long: isize) -> isize;
  }
  unsafe {
    SetWindowLongPtrW(hwnd, -21, ptr);
  }
}

unsafe extern "system" fn wnd_proc(
  hwnd: HWND,
  msg: u32,
  w_param: WPARAM,
  l_param: LPARAM,
) -> LRESULT {
  // WM_NCCREATE = 0x0081
  if msg == 0x0081 {
    let cs_ptr = l_param as *const *mut AppState;
    if !cs_ptr.is_null() {
      let state_ptr = unsafe { *cs_ptr };
      if !state_ptr.is_null() {
        unsafe {
          let st = &mut *state_ptr;
          st.hwnd = hwnd;
          let actual_dpi = GetDpiForWindow(hwnd).max(96);
          if actual_dpi != st.dpi {
            st.dpi = actual_dpi;
            st.fonts.destroy();
            st.fonts = Fonts::create(actual_dpi);
            st.header.header_h = st.s(54);
          }
          set_state_ptr(hwnd, state_ptr as isize);
        }
      }
    }
    return unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) };
  }

  let Some(state) = (unsafe { get_state(hwnd) }) else {
    return unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) };
  };

  match msg {
    WM_APP_START_SCAN => {
      state.uxtheme_applied = true;
      apply_preferred_app_dark_mode(hwnd, state.palette().is_dark);
      spawn_scan(hwnd, state.scan_gen);
      0
    }

    WM_APP_CARD_READY => {
      let raw = l_param as *mut WallpaperCard;
      if !raw.is_null() {
        let card = unsafe { Box::from_raw(raw) };
        if w_param == state.scan_gen {
          state.cards.push(*card);
          state.rebuild_filtered();
          state.invalidate();
        }
      }
      0
    }

    WM_APP_SCAN_DONE => {
      if w_param == state.scan_gen {
        state.scanning = false;
        state.invalidate();
      }
      0
    }

    WM_SIZE => {
      let mut rc = RECT::default();
      unsafe { GetClientRect(hwnd, &mut rc) };
      state.client_w = rc.width();
      state.client_h = rc.height();
      state.relayout();
      state.invalidate();
      0
    }

    WM_GETMINMAXINFO => {
      let mmi = unsafe { &mut *(l_param as *mut MINMAXINFO) };
      mmi.pt_min_track_size.x = state.s(540);
      mmi.pt_min_track_size.y = state.s(400);
      0
    }

    WM_ERASEBARKGROUND => 1,

    WM_PAINT => {
      state.paint();
      0
    }

    WM_DPICHANGED => {
      let new_dpi = loword(w_param) as u32;
      if new_dpi >= 96 {
        state.dpi = new_dpi;
        unsafe {
          state.fonts.destroy();
          state.fonts = Fonts::create(new_dpi);
        }
      }
      let suggested = unsafe { &*(l_param as *const RECT) };
      unsafe {
        SetWindowPos(
          hwnd,
          null_mut(),
          suggested.left,
          suggested.top,
          suggested.width(),
          suggested.height(),
          SWP_NOZORDER | SWP_NOACTIVATE,
        );
      }
      state.relayout();
      state.invalidate();
      0
    }

    WM_SETTINGCHANGE => {
      state.system_light = read_system_apps_use_light_theme();
      if state.theme_mode == ThemeMode::Auto {
        state.apply_theme_to_window();
      }
      0
    }

    WM_SETCURSOR => {
      if (l_param & 0xFFFF) as isize == HTCLIENT {
        let cursor_id = match state.hover {
          HitTarget::None => IDC_ARROW,
          _ => IDC_HAND,
        };
        unsafe {
          SetCursor(LoadCursorW(null_mut(), cursor_id as *const u16));
        }
        return 1;
      }
      unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
    }

    WM_MOUSEMOVE => {
      if !state.tracking_mouse {
        let mut tme = TRACKMOUSEEVENT {
          cb_size: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
          dw_flags: TME_LEAVE,
          hwnd_track: hwnd,
          dw_hover_time: 0,
        };
        unsafe { TrackMouseEvent(&mut tme) };
        state.tracking_mouse = true;
      }
      let x = get_x_lparam(l_param);
      let y = get_y_lparam(l_param);
      let new_hover = state.hit_test(x, y);
      if new_hover != state.hover {
        state.hover = new_hover;
        state.invalidate();
      }
      0
    }

    WM_MOUSELEAVE => {
      state.tracking_mouse = false;
      if state.hover != HitTarget::None {
        state.hover = HitTarget::None;
        state.invalidate();
      }
      0
    }

    WM_LBUTTONDOWN => {
      unsafe { SetFocus(hwnd) };
      let x = get_x_lparam(l_param);
      let y = get_y_lparam(l_param);
      state.pressed = state.hit_test(x, y);
      if let HitTarget::Card(idx) = state.pressed {
        state.selected_card = Some(idx);
        state.invalidate();
      }
      0
    }

    WM_LBUTTONUP => {
      let x = get_x_lparam(l_param);
      let y = get_y_lparam(l_param);
      let target = state.hit_test(x, y);
      let pressed = state.pressed;
      state.pressed = HitTarget::None;
      if target == pressed && target != HitTarget::None {
        state.execute_hit(target);
      }
      0
    }

    WM_LBUTTONDBLCLK => {
      let x = get_x_lparam(l_param);
      let y = get_y_lparam(l_param);
      if let HitTarget::Card(idx) = state.hit_test(x, y) {
        state.selected_card = Some(idx);
        state.open_card_in_viewer(idx);
      }
      0
    }

    WM_RBUTTONUP => {
      let x = get_x_lparam(l_param);
      let y = get_y_lparam(l_param);
      if let HitTarget::Card(idx)
      | HitTarget::CardSaveBtn(idx)
      | HitTarget::CardRevealBtn(idx) = state.hit_test(x, y)
      {
        state.selected_card = Some(idx);
        state.invalidate();
        let mut pt = POINT::default();
        unsafe { GetCursorPos(&mut pt) };
        state.show_card_context_menu(idx, pt.x, pt.y);
      }
      0
    }

    WM_CONTEXTMENU => {
      // Handle Shift+F10 / keyboard context menu
      if l_param == -1
        && let Some(idx) = state.selected_card
        && let Some(layout) = state.card_layouts.iter().find(|l| l.card_idx == idx)
      {
        let mut pt = POINT {
          x: (layout.card_rect.left + layout.card_rect.right) / 2,
          y: layout.card_rect.top - state.scroll_y + state.s(40),
        };
        unsafe { ClientToScreen(hwnd, &mut pt) };
        state.show_card_context_menu(idx, pt.x, pt.y);
        return 0;
      }
      unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
    }

    WM_MOUSEWHEEL => {
      let delta = hiword_i16(w_param) as i32;
      let step = state.s(64);
      let scroll_delta = -delta * step / 120;
      state.scroll_to(state.scroll_y + scroll_delta);
      0
    }

    WM_VSCROLL => {
      let code = loword(w_param);
      let line = state.s(48);
      let page = (state.viewport_h() - state.s(48)).max(line);
      let next = match code {
        SB_LINEUP => state.scroll_y - line,
        SB_LINEDOWN => state.scroll_y + line,
        SB_PAGEUP => state.scroll_y - page,
        SB_PAGEDOWN => state.scroll_y + page,
        SB_TOP => 0,
        SB_BOTTOM => state.max_scroll(),
        SB_THUMBTRACK | SB_THUMBPOSITION => {
          let mut si = SCROLLINFO {
            cb_size: std::mem::size_of::<SCROLLINFO>() as u32,
            f_mask: SIF_ALL,
            n_min: 0,
            n_max: 0,
            n_page: 0,
            n_pos: 0,
            n_track_pos: 0,
          };
          unsafe { GetScrollInfo(hwnd, SB_VERT, &mut si) };
          si.n_track_pos
        }
        _ => state.scroll_y,
      };
      state.scroll_to(next);
      0
    }

    WM_KEYDOWN => {
      let ctrl = unsafe { GetKeyState(VK_CONTROL) } < 0;
      match w_param {
        VK_F5 => state.start_refresh(),
        x if ctrl && x == b'R' as usize => state.start_refresh(),
        x if ctrl && x == b'S' as usize => {
          if let Some(idx) = state.selected_card {
            state.save_card_as(idx);
          }
        }
        x if ctrl && x == b'E' as usize => {
          if let Some(idx) = state.selected_card {
            state.reveal_card(idx);
          }
        }
        x if ctrl && x == b'G' as usize => {
          if let Some(idx) = state.selected_card {
            state.open_card_in_registry(idx);
          }
        }
        x if ctrl && x == b'C' as usize => {
          if let Some(idx) = state.selected_card {
            state.copy_card_info(idx);
          }
        }
        VK_RETURN => {
          if let Some(idx) = state.selected_card {
            state.open_card_in_viewer(idx);
          }
        }
        VK_UP => {
          if !move_selection(state, -(state.cols as isize)) {
            state.scroll_to(state.scroll_y - state.s(64));
          }
        }
        VK_DOWN => {
          if !move_selection(state, state.cols as isize) {
            state.scroll_to(state.scroll_y + state.s(64));
          }
        }
        VK_LEFT => {
          let _ = move_selection(state, -1);
        }
        VK_RIGHT => {
          let _ = move_selection(state, 1);
        }
        VK_PRIOR => state.scroll_to(state.scroll_y - state.viewport_h()),
        VK_NEXT => state.scroll_to(state.scroll_y + state.viewport_h()),
        VK_HOME => state.scroll_to(0),
        VK_END => state.scroll_to(state.max_scroll()),
        _ => {}
      }
      0
    }

    WM_SETFOCUS => {
      let _ = ScreenToClient; // silence unused if needed
      0
    }

    WM_TIMER => {
      if w_param == TIMER_TOAST_CLEAR {
        unsafe { KillTimer(hwnd, TIMER_TOAST_CLEAR) };
        state.toast_msg = None;
        state.invalidate();
      }
      0
    }

    WM_CLOSE => {
      let mut wp = WINDOWPLACEMENT::default();
      if unsafe { GetWindowPlacement(hwnd, &mut wp) } != 0 {
        save_settings(state.theme_mode, state.filter_mode, wp);
      }
      unsafe { DestroyWindow(hwnd) };
      0
    }

    WM_DESTROY => {
      unsafe {
        set_state_ptr(hwnd, 0);
        state.fonts.destroy();
        state.backbuf.destroy();
        drop(Box::from_raw(state));
        PostQuitMessage(0);
      }
      0
    }

    _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
  }
}

fn move_selection(state: &mut AppState, delta: isize) -> bool {
  if state.card_layouts.is_empty() {
    return false;
  }
  let cur_pos = state
    .selected_card
    .and_then(|sel| state.card_layouts.iter().position(|l| l.card_idx == sel));

  let next_pos = match cur_pos {
    Some(pos) => (pos as isize + delta).clamp(0, state.card_layouts.len() as isize - 1) as usize,
    None => 0,
  };

  let layout = &state.card_layouts[next_pos];
  state.selected_card = Some(layout.card_idx);

  let top_limit = state.header.header_h + state.s(12);
  let bottom_limit = state.client_h - state.s(12);
  let vis_top = layout.card_rect.top - state.scroll_y;
  let vis_bot = layout.card_rect.bottom - state.scroll_y;
  if vis_top < top_limit {
    state.scroll_to(layout.card_rect.top - top_limit);
  } else if vis_bot > bottom_limit {
    state.scroll_to(layout.card_rect.bottom - bottom_limit);
  } else {
    state.invalidate();
  }
  true
}

#[allow(dead_code)]
const _THUMB_CHECK: (u32, u32) = (THUMB_W, THUMB_H);
