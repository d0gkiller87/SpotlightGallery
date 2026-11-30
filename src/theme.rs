use crate::win32::{COLORREF, rgb};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum ThemeMode {
  Auto = 0,
  Light = 1,
  Dark = 2,
}

impl ThemeMode {
  pub fn from_u8(v: u8) -> Self {
    match v {
      1 => Self::Light,
      2 => Self::Dark,
      _ => Self::Auto,
    }
  }

  pub fn next(self) -> Self {
    match self {
      Self::Auto => Self::Light,
      Self::Light => Self::Dark,
      Self::Dark => Self::Auto,
    }
  }

  pub fn label(self) -> &'static str {
    match self {
      Self::Auto => "Theme: Auto",
      Self::Light => "Theme: Light",
      Self::Dark => "Theme: Dark",
    }
  }
}

#[derive(Clone, Copy)]
pub struct Palette {
  pub is_dark: bool,
  pub bg_canvas: COLORREF,
  pub bg_header: COLORREF,
  pub border_header: COLORREF,
  pub bg_card: COLORREF,
  pub bg_card_hover: COLORREF,
  pub border_card: COLORREF,
  pub border_card_hover: COLORREF,
  pub border_card_selected: COLORREF,
  pub border_card_active: COLORREF,
  pub bg_pill: COLORREF,
  pub bg_pill_hover: COLORREF,
  pub bg_pill_active: COLORREF,
  pub text_pill_active: COLORREF,
  pub text_primary: COLORREF,
  pub text_secondary: COLORREF,
  pub text_muted: COLORREF,
  pub badge_desktop_bg: COLORREF,
  pub badge_desktop_fg: COLORREF,
  pub badge_lock_bg: COLORREF,
  pub badge_lock_fg: COLORREF,
  pub badge_active_bg: COLORREF,
  pub badge_active_fg: COLORREF,
  pub badge_active_border: COLORREF,
  pub badge_active_dot: COLORREF,
  pub thumb_placeholder: COLORREF,
  pub overlay_btn_bg: COLORREF,
  pub overlay_btn_hover: COLORREF,
  pub overlay_btn_fg: COLORREF,
  pub overlay_btn_border: COLORREF,
}

pub const LIGHT_PALETTE: Palette = Palette {
  is_dark: false,
  bg_canvas: rgb(245, 246, 248),
  bg_header: rgb(255, 255, 255),
  border_header: rgb(227, 230, 236),
  bg_card: rgb(255, 255, 255),
  bg_card_hover: rgb(255, 255, 255),
  border_card: rgb(224, 228, 235),
  border_card_hover: rgb(156, 166, 182),
  border_card_selected: rgb(56, 108, 212),
  border_card_active: rgb(184, 214, 196),
  bg_pill: rgb(238, 240, 244),
  bg_pill_hover: rgb(226, 230, 238),
  bg_pill_active: rgb(28, 33, 43),
  text_pill_active: rgb(255, 255, 255),
  text_primary: rgb(23, 26, 33),
  text_secondary: rgb(90, 98, 112),
  text_muted: rgb(131, 139, 153),
  badge_desktop_bg: rgb(234, 239, 247),
  badge_desktop_fg: rgb(53, 84, 138),
  badge_lock_bg: rgb(243, 237, 229),
  badge_lock_fg: rgb(122, 86, 48),
  badge_active_bg: rgb(238, 248, 242),
  badge_active_fg: rgb(26, 112, 65),
  badge_active_border: rgb(184, 222, 199),
  badge_active_dot: rgb(38, 152, 88),
  thumb_placeholder: rgb(235, 238, 242),
  overlay_btn_bg: rgb(252, 253, 255),
  overlay_btn_hover: rgb(236, 240, 246),
  overlay_btn_fg: rgb(24, 28, 36),
  overlay_btn_border: rgb(206, 212, 222),
};

pub const DARK_PALETTE: Palette = Palette {
  is_dark: true,
  bg_canvas: rgb(19, 21, 24),
  bg_header: rgb(26, 29, 34),
  border_header: rgb(40, 44, 52),
  bg_card: rgb(28, 31, 37),
  bg_card_hover: rgb(34, 38, 46),
  border_card: rgb(42, 47, 56),
  border_card_hover: rgb(82, 91, 107),
  border_card_selected: rgb(96, 144, 236),
  border_card_active: rgb(48, 82, 63),
  bg_pill: rgb(37, 41, 49),
  bg_pill_hover: rgb(48, 53, 64),
  bg_pill_active: rgb(229, 233, 240),
  text_pill_active: rgb(19, 21, 24),
  text_primary: rgb(236, 239, 244),
  text_secondary: rgb(156, 164, 178),
  text_muted: rgb(111, 119, 133),
  badge_desktop_bg: rgb(34, 42, 54),
  badge_desktop_fg: rgb(143, 176, 232),
  badge_lock_bg: rgb(45, 39, 32),
  badge_lock_fg: rgb(214, 180, 138),
  badge_active_bg: rgb(23, 38, 30),
  badge_active_fg: rgb(126, 214, 165),
  badge_active_border: rgb(48, 88, 65),
  badge_active_dot: rgb(84, 200, 134),
  thumb_placeholder: rgb(37, 41, 50),
  overlay_btn_bg: rgb(28, 32, 39),
  overlay_btn_hover: rgb(44, 50, 61),
  overlay_btn_fg: rgb(236, 239, 244),
  overlay_btn_border: rgb(64, 72, 86),
};

pub fn resolve_palette(mode: ThemeMode, system_light: bool) -> &'static Palette {
  let use_dark = match mode {
    ThemeMode::Auto => !system_light,
    ThemeMode::Light => false,
    ThemeMode::Dark => true,
  };
  if use_dark {
    &DARK_PALETTE
  } else {
    &LIGHT_PALETTE
  }
}
