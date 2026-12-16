use super::*;
use std::path::Path;
const ROOT: &str = "/run/media/mmcblk0p1/Native Instruments/MINI-JV/jv880-roms";
extern "C" {
    pub fn jv_process_mode(offline: bool);
    fn jv_create(root: *const c_char) -> *mut c_void;
    fn jv_destroy(p: *mut c_void);
    fn jv_set(p: *mut c_void, k: *const c_char, v: *const c_char);
    fn jv_get(p: *mut c_void, k: *const c_char, v: *mut u8, n: i32) -> i32;
    fn jv_render(p: *mut c_void, out: *mut i16, n: i32);
    fn jv_midi(p: *mut c_void, msg: *const u8);
}
fn root() -> String {
    std::env::var("MINIJV_ROOT").unwrap_or_else(|_| ROOT.to_owned())
}
pub fn patches() -> Result<Vec<Vec<String>>, String> {
    let dir = Path::new(&root()).join("roms");
    for (n, size) in [
        ("rom1", 32768),
        ("rom2", 262144),
        ("waverom1", 2097152),
        ("waverom2", 2097152),
        ("nvram", 32768),
    ] {
        let p = dir.join(format!("jv880_{n}.bin"));
        if p.metadata().map(|m| m.len()).ok() != Some(size) {
            return Err(format!("Check {n}"));
        }
    }
    let text = std::fs::read_to_string(dir.join("catalog.tsv")).map_err(|_| "Check index")?;
    let banks: Vec<Vec<String>> = text
        .lines()
        .map(|line| line.split('\t').map(str::to_owned).collect())
        .collect();
    if banks.len() != SPECS[0].options.len() || banks.iter().any(|b| b.is_empty() || b.len() > 255)
    {
        return Err("Index size".to_owned());
    }
    Ok(banks)
}
pub struct Engine {
    p: *mut c_void,
    keys: Vec<CString>,
    pub ready: bool,
    pub deferred: Vec<u8>,
}
impl Engine {
    pub fn new() -> Self {
        let p = if patches().is_ok() {
            unsafe { jv_create(CString::new(root()).unwrap().as_ptr()) }
        } else {
            ptr::null_mut()
        };
        Self {
            p,
            keys: SPECS.iter().map(|s| CString::new(s.key).unwrap()).collect(),
            ready: false,
            deferred: Vec::new(),
        }
    }
    pub fn render(&mut self, buf: &mut [i16]) {
        if self.ready {
            unsafe { jv_render(self.p, buf.as_mut_ptr(), (buf.len() / 2) as i32) }
        } else {
            buf.fill(0)
        }
    }
    pub fn midi(&mut self, msg: &[u8; 3]) {
        if self.ready {
            unsafe { jv_midi(self.p, msg.as_ptr()) }
        }
    }
    pub fn update(&mut self) -> bool {
        if !self.ready && !self.p.is_null() {
            let mut buf = [0; 8];
            unsafe {
                jv_get(self.p, c"loading_complete".as_ptr(), buf.as_mut_ptr(), 8);
            }
            self.ready = buf[0] == b'1';
        }
        self.ready
    }
    pub fn block(&self, n: i32) {
        if !self.p.is_null() {
            unsafe {
                jv_set(
                    self.p,
                    c"host_block".as_ptr(),
                    CString::new(n.to_string()).unwrap().as_ptr(),
                )
            }
        }
    }
    pub fn value(&self, i: usize) -> Option<f64> {
        if !self.ready || (37..40).contains(&i) {
            return None;
        }
        let mut b = [0; 32];
        let n = unsafe { jv_get(self.p, self.keys[i].as_ptr(), b.as_mut_ptr(), 32) };
        if !(1..32).contains(&n) {
            return None;
        }
        let v = std::str::from_utf8(&b[..n as usize])
            .ok()?
            .trim()
            .parse::<f64>()
            .ok()?;
        let s = &SPECS[i];
        Some(((v - s.lo) / (s.hi - s.lo)).clamp(0., 1.))
    }
    pub fn change(&mut self, i: usize, x: f64) {
        let v = SPECS[i].plain(x) as i32;
        match i {
            37 => {
                let b = v + 8192;
                self.midi(&[224, (b & 127) as u8, (b >> 7) as u8])
            }
            38 => self.midi(&[176, 1, v as u8]),
            39 => self.midi(&[176, 64, (127 * v) as u8]),
            _ => {
                let mut buf = [0u8; 16];
                let mut k = 15;
                let mut n = v.unsigned_abs();
                loop {
                    k -= 1;
                    buf[k] = b'0' + (n % 10) as u8;
                    n /= 10;
                    if n == 0 {
                        break;
                    }
                }
                if v < 0 {
                    k -= 1;
                    buf[k] = b'-'
                }
                unsafe { jv_set(self.p, self.keys[i].as_ptr(), buf[k..].as_ptr().cast()) }
            }
        }
    }
    pub fn save(&self) -> Vec<u8> {
        if self.ready {
            let mut b = vec![0; 16384];
            let n = unsafe { jv_get(self.p, c"state".as_ptr(), b.as_mut_ptr(), 16384) };
            if n > 0 && n < 16384 {
                b.truncate(n as usize);
                return b;
            }
        }
        self.deferred.clone()
    }
    pub fn restore(&mut self, b: Vec<u8>) {
        if !self.p.is_null() && !b.is_empty() {
            if let Ok(c) = CString::new(b.as_slice()) {
                unsafe { jv_set(self.p, c"state".as_ptr(), c.as_ptr()) }
            }
        }
        self.deferred = b;
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        if !self.p.is_null() {
            unsafe { jv_destroy(self.p) }
        }
    }
}
