#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum JsonValue {
  Null,
  Bool(bool),
  Number,
  Str(String),
  Array(Vec<JsonValue>),
  Object(Vec<(String, JsonValue)>),
}

impl JsonValue {
  pub fn get(&self, key: &str) -> Option<&JsonValue> {
    match self {
      Self::Object(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
      _ => None,
    }
  }

  pub fn get_path(&self, path: &[&str]) -> Option<&JsonValue> {
    let mut cur = self;
    for key in path {
      cur = cur.get(key)?;
    }
    Some(cur)
  }

  pub fn as_str(&self) -> Option<&str> {
    match self {
      Self::Str(s) => Some(s.as_str()),
      _ => None,
    }
  }

  pub fn as_array(&self) -> Option<&[JsonValue]> {
    match self {
      Self::Array(items) => Some(items.as_slice()),
      _ => None,
    }
  }
}

pub fn parse(input: &str) -> Option<JsonValue> {
  let bytes = input.strip_prefix('\u{FEFF}').unwrap_or(input).as_bytes();
  let mut p = Parser { bytes, pos: 0 };
  let val = p.parse_value(0)?;
  p.skip_ws();
  if p.pos == p.bytes.len() {
    Some(val)
  } else {
    None
  }
}

struct Parser<'a> {
  bytes: &'a [u8],
  pos: usize,
}

impl<'a> Parser<'a> {
  fn skip_ws(&mut self) {
    while self.pos < self.bytes.len() {
      match self.bytes[self.pos] {
        b' ' | b'\t' | b'\r' | b'\n' => self.pos += 1,
        _ => break,
      }
    }
  }

  fn peek(&self) -> Option<u8> {
    self.bytes.get(self.pos).copied()
  }

  fn parse_value(&mut self, depth: usize) -> Option<JsonValue> {
    if depth > 64 {
      return None;
    }
    self.skip_ws();
    match self.peek()? {
      b'{' => self.parse_object(depth + 1),
      b'[' => self.parse_array(depth + 1),
      b'"' => self.parse_string().map(JsonValue::Str),
      b't' => {
        self.expect_bytes(b"true")?;
        Some(JsonValue::Bool(true))
      }
      b'f' => {
        self.expect_bytes(b"false")?;
        Some(JsonValue::Bool(false))
      }
      b'n' => {
        self.expect_bytes(b"null")?;
        Some(JsonValue::Null)
      }
      b'-' | b'0'..=b'9' => {
        self.skip_number()?;
        Some(JsonValue::Number)
      }
      _ => None,
    }
  }

  fn expect_bytes(&mut self, lit: &[u8]) -> Option<()> {
    if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
      self.pos += lit.len();
      Some(())
    } else {
      None
    }
  }

  fn parse_object(&mut self, depth: usize) -> Option<JsonValue> {
    self.pos += 1; // '{'
    self.skip_ws();
    let mut pairs = Vec::new();
    if self.peek() == Some(b'}') {
      self.pos += 1;
      return Some(JsonValue::Object(pairs));
    }
    loop {
      self.skip_ws();
      if self.peek() != Some(b'"') {
        return None;
      }
      let key = self.parse_string()?;
      self.skip_ws();
      if self.peek() != Some(b':') {
        return None;
      }
      self.pos += 1;
      let val = self.parse_value(depth)?;
      pairs.push((key, val));
      self.skip_ws();
      match self.peek()? {
        b',' => self.pos += 1,
        b'}' => {
          self.pos += 1;
          return Some(JsonValue::Object(pairs));
        }
        _ => return None,
      }
    }
  }

  fn parse_array(&mut self, depth: usize) -> Option<JsonValue> {
    self.pos += 1; // '['
    self.skip_ws();
    let mut items = Vec::new();
    if self.peek() == Some(b']') {
      self.pos += 1;
      return Some(JsonValue::Array(items));
    }
    loop {
      let val = self.parse_value(depth)?;
      items.push(val);
      self.skip_ws();
      match self.peek()? {
        b',' => self.pos += 1,
        b']' => {
          self.pos += 1;
          return Some(JsonValue::Array(items));
        }
        _ => return None,
      }
    }
  }

  fn parse_string(&mut self) -> Option<String> {
    self.pos += 1; // '"'
    let mut out = String::new();
    let mut chunk_start = self.pos;

    while self.pos < self.bytes.len() {
      let b = self.bytes[self.pos];
      if b == b'"' {
        let s = std::str::from_utf8(&self.bytes[chunk_start..self.pos]).ok()?;
        out.push_str(s);
        self.pos += 1;
        return Some(out);
      }
      if b == b'\\' {
        let s = std::str::from_utf8(&self.bytes[chunk_start..self.pos]).ok()?;
        out.push_str(s);
        self.pos += 1;
        let esc = *self.bytes.get(self.pos)?;
        self.pos += 1;
        match esc {
          b'"' => out.push('"'),
          b'\\' => out.push('\\'),
          b'/' => out.push('/'),
          b'b' => out.push('\x08'),
          b'f' => out.push('\x0C'),
          b'n' => out.push('\n'),
          b'r' => out.push('\r'),
          b't' => out.push('\t'),
          b'u' => {
            let code = self.parse_hex4()?;
            if (0xD800..=0xDBFF).contains(&code) {
              if self.bytes.get(self.pos..self.pos + 2) == Some(b"\\u") {
                self.pos += 2;
                let low = self.parse_hex4()?;
                if (0xDC00..=0xDFFF).contains(&low) {
                  let combined =
                    0x10000 + (((code as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                  out.push(char::from_u32(combined)?);
                } else {
                  out.push(char::REPLACEMENT_CHARACTER);
                }
              } else {
                out.push(char::REPLACEMENT_CHARACTER);
              }
            } else {
              out.push(char::from_u32(code as u32).unwrap_or(char::REPLACEMENT_CHARACTER));
            }
          }
          _ => return None,
        }
        chunk_start = self.pos;
      } else if b < 0x20 {
        return None;
      } else {
        self.pos += 1;
      }
    }
    None
  }

  fn parse_hex4(&mut self) -> Option<u16> {
    let slice = self.bytes.get(self.pos..self.pos + 4)?;
    let s = std::str::from_utf8(slice).ok()?;
    let val = u16::from_str_radix(s, 16).ok()?;
    self.pos += 4;
    Some(val)
  }

  fn skip_number(&mut self) -> Option<()> {
    if self.peek() == Some(b'-') {
      self.pos += 1;
    }
    match self.peek()? {
      b'0' => self.pos += 1,
      b'1'..=b'9' => {
        self.pos += 1;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
          self.pos += 1;
        }
      }
      _ => return None,
    }
    if self.peek() == Some(b'.') {
      self.pos += 1;
      if !matches!(self.peek(), Some(b'0'..=b'9')) {
        return None;
      }
      while matches!(self.peek(), Some(b'0'..=b'9')) {
        self.pos += 1;
      }
    }
    if matches!(self.peek(), Some(b'e' | b'E')) {
      self.pos += 1;
      if matches!(self.peek(), Some(b'+' | b'-')) {
        self.pos += 1;
      }
      if !matches!(self.peek(), Some(b'0'..=b'9')) {
        return None;
      }
      while matches!(self.peek(), Some(b'0'..=b'9')) {
        self.pos += 1;
      }
    }
    Some(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_spotlight_like_json_with_unicode_escapes() {
    let raw = r#"{"name":"LockScreen","properties":{"landscapeImage":{"image":"C:\\Users\\test\\img"}},"items":[{"entityId":123,"properties":{"description":{"text":"Z\u00fcrich, Switzerland \uD83C\uDFD4\uFE0F"},"copyright":{"text":"A / B"}}}]}"#;
    let v = parse(raw).expect("valid json");
    assert_eq!(v.get("name").and_then(JsonValue::as_str), Some("LockScreen"));
    assert_eq!(
      v.get_path(&["properties", "landscapeImage", "image"]).and_then(JsonValue::as_str),
      Some("C:\\Users\\test\\img")
    );
    let item = &v.get("items").and_then(JsonValue::as_array).unwrap()[0];
    assert_eq!(
      item.get_path(&["properties", "description", "text"]).and_then(JsonValue::as_str),
      Some("Zürich, Switzerland 🏔️")
    );
  }
}
