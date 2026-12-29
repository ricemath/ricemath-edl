//! The config text of `spec/settings.md` sections 3 and 4: the `.yml` form and the `.env` form.
//!
//! One parser serves both forms. It knows no field: it looks keys up in the table of `settings`.
//! Nothing here allocates memory.
#![expect(
    clippy::indexing_slicing,
    reason = "byte offsets are checked by the parser before they are used"
)]

use crate::settings::{Access, Kind, Range, Settings, TABLE, resolve};
use crate::uncertain::Measured;
use core::fmt;

/// The section name of this library in a config file.
const SECTION: &str = "edl";
/// The start of the name of an environment variable of this library.
const PREFIX: &str = "RICEMATH_EDL_";

/// The kind of a config error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigErrorKind {
    /// The key is not a setting of this library.
    UnknownKey,
    /// The name is not a named set of that field.
    UnknownSet,
    /// The text is not a finite number.
    BadNumber,
    /// The value is outside its range.
    OutOfRange,
    /// A standard deviation is negative.
    NegativeStdDev,
    /// The text is not in the accepted form.
    BadSyntax,
    /// A block is nested deeper than two levels.
    TooDeep,
    /// A key occurs two times.
    DuplicateKey,
    /// The section occurs two times.
    DuplicateSection,
    /// Correct YAML outside the accepted subset (a list, an anchor, a flow mapping).
    NotSupported,
}

impl ConfigErrorKind {
    fn text(self) -> &'static str {
        match self {
            Self::UnknownKey => "unknown key",
            Self::UnknownSet => "unknown set name",
            Self::BadNumber => "not a finite number",
            Self::OutOfRange => "value is outside its range",
            Self::NegativeStdDev => "standard deviation is negative",
            Self::BadSyntax => "text is not in the accepted form",
            Self::TooDeep => "block is nested too deep",
            Self::DuplicateKey => "key occurs two times",
            Self::DuplicateSection => "section occurs two times",
            Self::NotSupported => "YAML form is not supported",
        }
    }
}

/// An error of the config text: the kind, the line (first line 1; 0 for a call of `set`)
/// and the byte range of the key or value that is wrong.
///
/// ```
/// use ricemath_edl::Settings;
/// let e = Settings::DEFAULT.apply_yaml("edl:\n  nope: 1\n").unwrap_err();
/// assert_eq!(e.to_string(), "line 2: unknown key");
/// assert_eq!(&"edl:\n  nope: 1\n"[e.start as usize..e.end as usize], "nope");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigError {
    /// The kind.
    pub kind: ConfigErrorKind,
    /// The line number, first line 1; 0 for a call of `set`.
    pub line: u32,
    /// Start byte of the wrong text.
    pub start: u32,
    /// End byte (exclusive) of the wrong text.
    pub end: u32,
}

impl ConfigError {
    pub(crate) const fn new(kind: ConfigErrorKind, line: u32, start: u32, end: u32) -> Self {
        Self {
            kind,
            line,
            start,
            end,
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.kind.text())
    }
}

#[cfg(feature = "std")]
impl core::error::Error for ConfigError {}

/// A key text as the two forms write it.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Spec<'a> {
    /// The key itself (`constants.speed_of_light`).
    Plain(&'a str),
    /// A block name and the key inside the block.
    Nested(&'a str, &'a str),
    /// The part of an environment variable name after the prefix.
    Env(&'a str),
}

impl Spec<'_> {
    pub(crate) fn matches(&self, key: &str) -> bool {
        match *self {
            Spec::Plain(s) => s == key,
            Spec::Nested(p, c) => {
                key.len() == p.len() + 1 + c.len()
                    && key.starts_with(p)
                    && key.as_bytes()[p.len()] == b'.'
                    && key.ends_with(c)
            }
            Spec::Env(rest) => env_matches(rest, key),
        }
    }

    pub(crate) fn strip_sd(&self) -> Option<Self> {
        match *self {
            Spec::Plain(s) => s.strip_suffix("_sd").map(Spec::Plain),
            Spec::Nested(p, c) => c.strip_suffix("_sd").map(|c| Spec::Nested(p, c)),
            Spec::Env(s) => s.strip_suffix("_SD").map(Spec::Env),
        }
    }
}

/// `rest` is the key in capitals with `__` for each `.`.
fn env_matches(rest: &str, key: &str) -> bool {
    let r = rest.as_bytes();
    let mut j = 0;
    for &b in key.as_bytes() {
        if b == b'.' {
            if r.get(j) != Some(&b'_') || r.get(j + 1) != Some(&b'_') {
                return false;
            }
            j += 2;
        } else {
            if r.get(j) != Some(&b.to_ascii_uppercase()) {
                return false;
            }
            j += 1;
        }
    }
    j == r.len()
}

fn offset(base: &str, part: &str) -> u32 {
    let d = (part.as_ptr() as usize).wrapping_sub(base.as_ptr() as usize);
    u32::try_from(d).unwrap_or(u32::MAX)
}

fn err_at(kind: ConfigErrorKind, line: u32, base: &str, part: &str) -> ConfigError {
    let s = offset(base, part);
    let len = u32::try_from(part.len()).unwrap_or(u32::MAX);
    ConfigError::new(kind, line, s, s.saturating_add(len))
}

/// One resolved `key: value` item of a text.
#[derive(Clone, Copy)]
struct Item<'a> {
    text: &'a str,
    idx: usize,
    kind: Kind,
    key: &'a str,
    value: &'a str,
    line: u32,
}

impl Item<'_> {
    fn error(&self, kind: ConfigErrorKind, on_key: bool) -> ConfigError {
        err_at(
            kind,
            self.line,
            self.text,
            if on_key { self.key } else { self.value },
        )
    }
}

/// The number text of both forms: a decimal number, or a fraction `p/q` (`spec/exact.md` section 4).
fn parse_number(s: &str) -> Option<f64> {
    if s.contains('/') {
        return parse_fraction(s);
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// An optional sign, digits, `/`, digits; the value is `exact::fraction`.
fn parse_fraction(s: &str) -> Option<f64> {
    let (p, q) = s.split_once('/')?;
    let (negative, digits) = match p.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, p.strip_prefix('+').unwrap_or(p)),
    };
    let all_digits = |d: &str| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit());
    if !all_digits(digits) || !all_digits(q) {
        return None;
    }
    let num = i64::try_from(digits.parse::<u64>().ok()?).ok()?;
    let den = q.parse::<i64>().ok()?;
    crate::exact::fraction(if negative { -num } else { num }, den)
}

fn apply_item(work: &mut Settings, it: &Item<'_>) -> Result<(), ConfigError> {
    match (&TABLE[it.idx].access, it.kind) {
        (Access::Set { select }, Kind::Select) => {
            if select(work, it.value) {
                Ok(())
            } else {
                Err(it.error(ConfigErrorKind::UnknownSet, false))
            }
        }
        (Access::Num { set, range, .. }, Kind::Value) => {
            let v = parse_number(it.value)
                .ok_or_else(|| it.error(ConfigErrorKind::BadNumber, false))?;
            check_range(range, v).map_err(|k| it.error(k, false))?;
            set(work, Measured::exact(v));
            Ok(())
        }
        (Access::Num { get, set, .. }, Kind::Sd) => {
            let v = parse_number(it.value)
                .ok_or_else(|| it.error(ConfigErrorKind::BadNumber, false))?;
            if v < 0.0 {
                return Err(it.error(ConfigErrorKind::NegativeStdDev, false));
            }
            set(work, Measured::known(get(work).value(), v));
            Ok(())
        }
        _ => Err(it.error(ConfigErrorKind::UnknownKey, true)),
    }
}

fn check_range(range: &Range, v: f64) -> Result<(), ConfigErrorKind> {
    if range.contains(v) {
        Ok(())
    } else {
        Err(ConfigErrorKind::OutOfRange)
    }
}

/// Applies all items to a copy, in three passes (sets, values, standard deviations), then commits.
fn run<'a, I>(
    settings: &mut Settings,
    items: &I,
    check_duplicates: bool,
) -> Result<usize, ConfigError>
where
    I: Iterator<Item = Result<Item<'a>, ConfigError>> + Clone,
{
    let mut count = 0;
    for (i, r) in items.clone().enumerate() {
        let item = r?;
        if check_duplicates {
            for earlier in items.clone().take(i).flatten() {
                if earlier.idx == item.idx && earlier.kind == item.kind {
                    return Err(item.error(ConfigErrorKind::DuplicateKey, true));
                }
            }
        }
        count += 1;
    }
    let mut work = *settings;
    for pass in [Kind::Select, Kind::Value, Kind::Sd] {
        for item in items.clone().flatten() {
            if item.kind == pass {
                apply_item(&mut work, &item)?;
            }
        }
    }
    *settings = work;
    Ok(count)
}

#[derive(Clone)]
struct Lines<'a> {
    text: &'a str,
    pos: usize,
    no: u32,
}

impl<'a> Iterator for Lines<'a> {
    type Item = (u32, &'a str);
    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.text.len() {
            return None;
        }
        let rest = &self.text[self.pos..];
        let (raw, adv) = match rest.find('\n') {
            Some(i) => (&rest[..i], i + 1),
            None => (rest, rest.len()),
        };
        self.pos += adv;
        self.no += 1;
        Some((self.no, raw.strip_suffix('\r').unwrap_or(raw)))
    }
}

fn lines(text: &str) -> Lines<'_> {
    Lines {
        text,
        pos: 0,
        no: 0,
    }
}

fn leading(raw: &str) -> usize {
    raw.len() - raw.trim_start_matches([' ', '\t']).len()
}

/// A parsed `key: value` line of the `.yml` form (`value` is empty for a block header).
struct Parsed<'a> {
    indent: usize,
    key: &'a str,
    value: &'a str,
}

fn parse_line<'a>(text: &'a str, no: u32, raw: &'a str) -> Result<Option<Parsed<'a>>, ConfigError> {
    let lead = leading(raw);
    let content = &raw[lead..];
    if content.is_empty() || content.starts_with('#') {
        return Ok(None);
    }
    let bad = |k, part| err_at(k, no, text, part);
    if raw[..lead].contains('\t') {
        return Err(bad(ConfigErrorKind::BadSyntax, &raw[..lead]));
    }
    if content == "-" || content.starts_with("- ") {
        return Err(bad(ConfigErrorKind::NotSupported, content));
    }
    let b = content.as_bytes();
    let colon = (0..b.len()).find(|&i| b[i] == b':' && (i + 1 == b.len() || b[i + 1] == b' '));
    let Some(colon) = colon else {
        return Err(bad(ConfigErrorKind::BadSyntax, content));
    };
    let key = content[..colon].trim_end();
    if key.is_empty() || key.contains(' ') || key.contains('#') {
        return Err(bad(ConfigErrorKind::BadSyntax, content));
    }
    if key.starts_with(['&', '*', '!', '?', '[', '{', '"', '\'']) {
        return Err(bad(ConfigErrorKind::NotSupported, key));
    }
    let rest = content[colon + 1..].trim_start_matches(' ');
    let value = if rest.is_empty() || rest.starts_with('#') {
        &rest[..0]
    } else if let Some(q) = rest.strip_prefix(['"', '\'']) {
        let quote = rest.as_bytes()[0] as char;
        let Some(end) = q.find(quote) else {
            return Err(bad(ConfigErrorKind::BadSyntax, rest));
        };
        let after = &q[end + 1..];
        let t = after.trim_start_matches(' ');
        if !(t.is_empty() || (t.len() < after.len() && t.starts_with('#'))) {
            return Err(bad(ConfigErrorKind::BadSyntax, after));
        }
        if end == 0 {
            return Err(bad(ConfigErrorKind::BadSyntax, rest));
        }
        &q[..end]
    } else if rest.starts_with(['{', '[', '&', '*', '!', '|', '>', '%', '@']) {
        let token = rest.split(' ').next().unwrap_or(rest);
        return Err(bad(ConfigErrorKind::NotSupported, token));
    } else {
        let end = rest.find(" #").unwrap_or(rest.len());
        let token = rest[..end].trim_end();
        if (token.contains(' ') || token.contains('\t')) && !token.contains('/') {
            return Err(bad(ConfigErrorKind::BadSyntax, token));
        }
        token
    };
    Ok(Some(Parsed {
        indent: lead,
        key,
        value,
    }))
}

#[derive(Clone)]
struct YamlIter<'a> {
    text: &'a str,
    lines: Lines<'a>,
    in_section: bool,
    seen: bool,
    parent: Option<(&'a str, usize)>,
}

impl<'a> YamlIter<'a> {
    /// The first significant line after this one, when it is indented more than `indent`.
    fn deeper(&self, indent: usize) -> Option<(u32, &'a str)> {
        for (no, raw) in self.lines.clone() {
            let content = raw.trim_start_matches([' ', '\t']);
            if content.is_empty() || content.starts_with('#') {
                continue;
            }
            return if leading(raw) > indent {
                Some((no, content))
            } else {
                None
            };
        }
        None
    }

    fn resolve(
        &self,
        no: u32,
        parent: Option<&'a str>,
        p: &Parsed<'a>,
    ) -> Result<Item<'a>, ConfigError> {
        let unknown = || err_at(ConfigErrorKind::UnknownKey, no, self.text, p.key);
        let (spec, select_only) = match parent {
            Some(name) if p.key == "set" => (Spec::Plain(name), true),
            Some(name) => (Spec::Nested(name, p.key), false),
            None => (Spec::Plain(p.key), false),
        };
        let (idx, kind) = resolve(spec).ok_or_else(unknown)?;
        if select_only && kind != Kind::Select {
            return Err(unknown());
        }
        Ok(Item {
            text: self.text,
            idx,
            kind,
            key: p.key,
            value: p.value,
            line: no,
        })
    }
}

impl<'a> Iterator for YamlIter<'a> {
    type Item = Result<Item<'a>, ConfigError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let (no, raw) = self.lines.next()?;
            let lead = leading(raw);
            let content = &raw[lead..];
            if content.is_empty() || content.starts_with('#') {
                continue;
            }
            if lead == 0 {
                self.parent = None;
                let is_section = content
                    .strip_prefix(SECTION)
                    .map(|r| r.trim_start_matches(' '))
                    .is_some_and(|r| {
                        r.starts_with(':') && (r.len() == 1 || r.as_bytes()[1] == b' ')
                    });
                self.in_section = is_section;
                if is_section {
                    if self.seen {
                        return Some(Err(err_at(
                            ConfigErrorKind::DuplicateSection,
                            no,
                            self.text,
                            &content[..SECTION.len()],
                        )));
                    }
                    self.seen = true;
                    match parse_line(self.text, no, raw) {
                        Err(e) => return Some(Err(e)),
                        Ok(Some(p)) if !p.value.is_empty() => {
                            return Some(Err(err_at(
                                ConfigErrorKind::BadSyntax,
                                no,
                                self.text,
                                p.value,
                            )));
                        }
                        Ok(_) => {}
                    }
                }
                continue;
            }
            if !self.in_section {
                continue;
            }
            let p = match parse_line(self.text, no, raw) {
                Err(e) => return Some(Err(e)),
                Ok(None) => continue,
                Ok(Some(p)) => p,
            };
            let parent = match self.parent {
                Some((name, indent)) if p.indent > indent => Some(name),
                _ => {
                    self.parent = None;
                    None
                }
            };
            if p.value.is_empty() {
                let deeper = self.deeper(p.indent);
                if parent.is_some() {
                    return Some(Err(match deeper {
                        Some((n, content)) => {
                            err_at(ConfigErrorKind::TooDeep, n, self.text, content)
                        }
                        None => err_at(ConfigErrorKind::BadSyntax, no, self.text, p.key),
                    }));
                }
                if deeper.is_some() {
                    self.parent = Some((p.key, p.indent));
                    continue;
                }
                return Some(Err(err_at(
                    ConfigErrorKind::BadSyntax,
                    no,
                    self.text,
                    p.key,
                )));
            }
            return Some(self.resolve(no, parent, &p));
        }
    }
}

#[derive(Clone)]
struct EnvIter<'a> {
    text: &'a str,
    lines: Lines<'a>,
}

fn unquote(v: &str) -> &str {
    for q in ['"', '\''] {
        if let Some(inner) = v.strip_prefix(q).and_then(|r| r.strip_suffix(q)) {
            return inner;
        }
    }
    v
}

fn env_item<'a>(
    text: &'a str,
    no: u32,
    name: &'a str,
    value: &'a str,
) -> Result<Item<'a>, ConfigError> {
    let rest = &name[PREFIX.len()..];
    let (idx, kind) = resolve(Spec::Env(rest))
        .ok_or_else(|| err_at(ConfigErrorKind::UnknownKey, no, text, name))?;
    Ok(Item {
        text,
        idx,
        kind,
        key: name,
        value,
        line: no,
    })
}

impl<'a> Iterator for EnvIter<'a> {
    type Item = Result<Item<'a>, ConfigError>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let (no, raw) = self.lines.next()?;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let line = line.strip_prefix("export ").map_or(line, str::trim_start);
            let Some((name, value)) = line.split_once('=') else {
                if line.starts_with(PREFIX) {
                    return Some(Err(err_at(ConfigErrorKind::BadSyntax, no, self.text, line)));
                }
                continue;
            };
            let name = name.trim_end();
            if !name.starts_with(PREFIX) {
                continue;
            }
            return Some(env_item(self.text, no, name, unquote(value.trim())));
        }
    }
}

impl Settings {
    /// Applies the section `edl` of a YAML text; gives the number of `key: value` lines applied.
    /// Sections of other libraries are ignored. Nothing changes when it returns an error.
    ///
    /// # Errors
    /// A [`ConfigError`] with the kind, line and byte range of the wrong text.
    ///
    /// ```
    /// let mut s = ricemath_edl::Settings::DEFAULT;
    /// let n = s.apply_yaml("edl:\n  constants.speed_of_light: 3e8\n").unwrap();
    /// assert_eq!(n, 1);
    /// assert_eq!(s.constants.speed_of_light.value(), 3e8);
    /// ```
    pub fn apply_yaml(&mut self, text: &str) -> Result<usize, ConfigError> {
        let it = YamlIter {
            text,
            lines: lines(text),
            in_section: false,
            seen: false,
            parent: None,
        };
        run(self, &it, true)
    }

    /// Applies the text of a `.env` file; gives the number of lines applied.
    /// Lines whose name does not start with `RICEMATH_EDL_` are ignored.
    ///
    /// # Errors
    /// A [`ConfigError`]; nothing changes when it returns an error.
    ///
    /// ```
    /// let mut s = ricemath_edl::Settings::DEFAULT;
    /// let n = s.apply_env_text("RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT=3e8\nPATH=/bin\n").unwrap();
    /// assert_eq!(n, 1);
    /// ```
    pub fn apply_env_text(&mut self, text: &str) -> Result<usize, ConfigError> {
        run(
            self,
            &EnvIter {
                text,
                lines: lines(text),
            },
            false,
        )
    }

    /// Applies one environment variable; `false` when the name is not for this library.
    ///
    /// # Errors
    /// A [`ConfigError`] (line 1); nothing changes when it returns an error.
    ///
    /// ```
    /// let mut s = ricemath_edl::Settings::DEFAULT;
    /// assert!(s.apply_env_var("RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT", "3e8").unwrap());
    /// assert!(!s.apply_env_var("HOME", "/root").unwrap());
    /// ```
    pub fn apply_env_var(&mut self, name: &str, value: &str) -> Result<bool, ConfigError> {
        if !name.starts_with(PREFIX) {
            return Ok(false);
        }
        let item = env_item(name, 1, name, value)?;
        run(self, &core::iter::once(Ok(item)), false)?;
        Ok(true)
    }

    /// The defaults, then [`Settings::apply_yaml`].
    ///
    /// # Errors
    /// A [`ConfigError`].
    ///
    /// ```
    /// let s = ricemath_edl::Settings::from_yaml("edl:\n  constants.parsec: 3e16\n").unwrap();
    /// assert_eq!(s.constants.parsec.value(), 3e16);
    /// ```
    pub fn from_yaml(text: &str) -> Result<Self, ConfigError> {
        let mut s = Self::DEFAULT;
        s.apply_yaml(text)?;
        Ok(s)
    }

    /// The full settings as config text. `from_yaml` of this text gives equal settings
    /// when the key of each set field is a named set.
    ///
    /// ```
    /// let text = ricemath_edl::Settings::DEFAULT.yaml().to_string();
    /// assert!(text.starts_with("edl:\n"));
    /// ```
    #[must_use]
    pub fn yaml(&self) -> impl fmt::Display + '_ {
        YamlView(self)
    }

    /// FNV-1a (64 bit) of the bytes of [`Settings::yaml`]. It is not a security hash.
    ///
    /// ```
    /// let a = ricemath_edl::Settings::DEFAULT;
    /// let mut b = a;
    /// b.constants.parsec = ricemath_edl::Measured::exact(3e16);
    /// assert_ne!(a.fingerprint(), b.fingerprint());
    /// ```
    #[must_use]
    pub fn fingerprint(&self) -> u64 {
        use fmt::Write;
        let mut h = Fnv(0xcbf2_9ce4_8422_2325);
        let _ = write!(h, "{}", self.yaml());
        h.0
    }
}

struct Fnv(u64);

impl fmt::Write for Fnv {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for b in s.bytes() {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0100_0000_01b3);
        }
        Ok(())
    }
}

/// A value as written text: an exact value can be a fraction (`spec/exact.md` section 4 rule 5).
struct Number(f64, f64);

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let v = self.0;
        if self.1 == 0.0
            && v.is_finite()
            && libm::trunc(v).to_bits() != v.to_bits()
            && sig_digits(v) > 15
        {
            let limit = 100_000_i64;
            let mut q = 2;
            while q <= limit {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "small counts convert to f64 exactly"
                )]
                let scaled = v * q as f64;
                let p = libm::round(scaled);
                if (p - scaled).abs() < 0.5 && p.abs() <= 9.0e15 {
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "the value is checked to be in range first"
                    )]
                    let p = p as i64;
                    if crate::exact::fraction(p, q).is_some_and(|r| r.to_bits() == v.to_bits()) {
                        return write!(f, "{p}/{q}");
                    }
                }
                q += 1;
            }
        }
        write!(f, "{v}")
    }
}

/// The number of significant digits of the shortest decimal text of `v` (no memory is allocated).
fn sig_digits(v: f64) -> usize {
    struct Count(usize, bool);
    impl fmt::Write for Count {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            for b in s.bytes() {
                if b == b'e' {
                    self.1 = true;
                }
                if !self.1 && b.is_ascii_digit() {
                    self.0 += 1;
                }
            }
            Ok(())
        }
    }
    let mut c = Count(0, false);
    let _ = fmt::write(&mut c, format_args!("{:e}", v.abs()));
    c.0
}

struct YamlView<'a>(&'a Settings);

impl fmt::Display for YamlView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{SECTION}:")?;
        let s = self.0;
        for e in TABLE {
            match &e.access {
                Access::Num { get, .. } if !e.key.contains('.') => {
                    let v = get(s);
                    writeln!(f, "  {}: {}", e.key, Number(v.value(), v.std_dev()))?;
                    if v.std_dev() != 0.0 {
                        writeln!(f, "  {}_sd: {}", e.key, v.std_dev())?;
                    }
                }
                Access::Num { .. } => {}
                Access::Set { .. } => {
                    let set_key = s.constants.key;
                    writeln!(f, "  {}:  # {}", e.key, set_key)?;
                    if crate::settings::Constants::by_key(set_key).is_some() {
                        writeln!(f, "    set: {set_key}  # {set_key}")?;
                    }
                    let prefix_len = e.key.len() + 1;
                    for c in TABLE {
                        if c.key
                            .strip_prefix(e.key)
                            .is_none_or(|r| !r.starts_with('.'))
                        {
                            continue;
                        }
                        if let Access::Num { get, .. } = &c.access {
                            let v = get(s);
                            let name = &c.key[prefix_len..];
                            writeln!(
                                f,
                                "    {name}: {}  # {set_key}",
                                Number(v.value(), v.std_dev())
                            )?;
                            if v.std_dev() != 0.0 {
                                writeln!(f, "    {name}_sd: {}  # {set_key}", v.std_dev())?;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
