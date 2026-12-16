#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::cell::Cell;
use std::ffi::{c_char, c_void, CString};

use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};

use vst3::{uid, Class, ComRef, ComWrapper, Steinberg::Vst::*, Steinberg::*};

fn copy_cstring(src: &str, dst: &mut [c_char]) {
    let c_string = CString::new(src).unwrap_or_else(|_| CString::default());
    let bytes = c_string.as_bytes_with_nul();

    for (src, dst) in bytes.iter().zip(dst.iter_mut()) {
        *dst = *src as c_char;
    }

    if bytes.len() > dst.len() {
        if let Some(last) = dst.last_mut() {
            *last = 0;
        }
    }
}

fn copy_wstring(src: &str, dst: &mut [TChar]) {
    let mut len = 0;
    for (src, dst) in src.encode_utf16().zip(dst.iter_mut()) {
        *dst = src as TChar;
        len += 1;
    }

    if len < dst.len() {
        dst[len] = 0;
    } else if let Some(last) = dst.last_mut() {
        *last = 0;
    }
}

// VST3 plumbing adapted from vst3-rs 0.3 gain.rs (see VST3-RS-LICENSE).
mod engine;
use engine::Engine;

const PLUGIN_NAME: &str = "MINI-JV";
struct Spec {
    key: &'static str,
    name: &'static str,
    lo: f64,
    hi: f64,
    options: &'static [&'static str],
}
include!("bank.rs");
impl Spec {
    fn steps(&self) -> i32 {
        (self.hi - self.lo) as i32
    }
    fn plain(&self, x: f64) -> f64 {
        let v = self.lo + x.clamp(0., 1.) * (self.hi - self.lo);
        if self.steps() > 0 {
            v.round()
        } else {
            v
        }
    }
}
// Keep the original 264-value state prefix. Seven shared pages route to one of four tones.
const SHARED_END: usize = 96;
// Keep the public IDs contiguous. The 264 engine slots remain private.
const SELECT: usize = SHARED_END;
static SELECTOR: Spec = Spec {
    key: "edit_tone",
    name: "EDIT TONE",
    lo: 0.,
    hi: 3.,
    options: &["Tone 1", "Tone 2", "Tone 3", "Tone 4"],
};
fn spec(id: usize) -> Option<&'static Spec> {
    if id == SELECT {
        Some(&SELECTOR)
    } else {
        SPECS.get(id)
    }
}
fn route(i: usize, tone: usize) -> usize {
    if (40..SHARED_END).contains(&i) {
        i + 56 * tone
    } else {
        i
    }
}
struct Voice {
    tone: usize,
    refresh: usize,
    engine: Engine,
    pending: [Option<f64>; N],
    poll: usize,
    rate: f64,
    phase: f64,
    prev: [f32; 2],
    next: [f32; 2],
}
impl Voice {
    fn new() -> Self {
        Self {
            tone: 0,
            refresh: 0,
            engine: Engine::new(),
            pending: [None; N],
            poll: 0,
            rate: 44100.,
            phase: 1.,
            prev: [0.; 2],
            next: [0.; 2],
        }
    }
    fn render(&mut self, mut l: &mut [f32], mut r: &mut [f32]) {
        let mut buf = [0i16; 256];
        while !l.is_empty() {
            let n = l.len().min(128);
            let step = 44100. / self.rate;
            let count = (self.phase + step * (n - 1) as f64).floor() as usize;
            if count > 0 {
                self.engine.render(&mut buf[..2 * count]);
            }
            let mut j = 0;
            for i in 0..n {
                if self.phase >= 1. {
                    self.prev = self.next;
                    self.next = [buf[j] as f32 / 32768., buf[j + 1] as f32 / 32768.];
                    j += 2;
                    self.phase -= 1.;
                }
                let t = self.phase as f32;
                l[i] = self.prev[0] * (1. - t) + self.next[0] * t;
                r[i] = self.prev[1] * (1. - t) + self.next[1] * t;
                self.phase += step;
            }
            l = &mut l[n..];
            r = &mut r[n..];
        }
    }
}
unsafe fn read_state(stream: *mut IBStream) -> Option<[f64; N]> {
    let s = ComRef::from_raw(stream)?;
    let mut v = [0f64; N];
    let mut bytes = 0;
    if s.read(v.as_mut_ptr().cast(), (N * 8) as i32, &mut bytes) != kResultOk
        || bytes != (N * 8) as i32
        || !v.iter().all(|x| (0.0..=1.0).contains(x))
    {
        return None;
    }
    Some(v)
}
struct Processor {
    values: [AtomicU64; N],
    voice: std::sync::Mutex<Voice>,
}
impl Class for Processor {
    type Interfaces = (IComponent, IAudioProcessor, IProcessContextRequirements);
}

impl Processor {
    const CID: TUID = uid(0x880C7B01, 0x54224A00, 0xAA69301A, 0xF318797D);

    fn new() -> Processor {
        Processor {
            values: DEFAULTS.map(|x| AtomicU64::new(x.to_bits())),
            voice: std::sync::Mutex::new(Voice::new()),
        }
    }
}

impl IPluginBaseTrait for Processor {
    unsafe fn initialize(&self, _context: *mut FUnknown) -> tresult {
        kResultOk
    }

    unsafe fn terminate(&self) -> tresult {
        kResultOk
    }
}

impl IComponentTrait for Processor {
    unsafe fn getControllerClassId(&self, class_id: *mut TUID) -> tresult {
        *class_id = Controller::CID;
        kResultOk
    }

    unsafe fn setIoMode(&self, _mode: IoMode) -> tresult {
        kResultOk
    }

    unsafe fn getBusCount(&self, media: MediaType, dir: BusDirection) -> i32 {
        i32::from(matches!((media, dir), (0, 1) | (1, 0)))
    }
    unsafe fn getBusInfo(
        &self,
        media: MediaType,
        dir: BusDirection,
        index: i32,
        bus: *mut BusInfo,
    ) -> tresult {
        if index != 0 || self.getBusCount(media, dir) == 0 {
            return kInvalidArgument;
        }
        let b = &mut *bus;
        b.mediaType = media;
        b.direction = dir;
        b.busType = 0;
        b.flags = 1;
        b.channelCount = if media == 0 { 2 } else { 16 };
        copy_wstring(if media == 0 { "Stereo" } else { "Notes" }, &mut b.name);
        kResultOk
    }
    unsafe fn getRoutingInfo(
        &self,
        _in_info: *mut RoutingInfo,
        _out_info: *mut RoutingInfo,
    ) -> tresult {
        kNotImplemented
    }

    unsafe fn activateBus(
        &self,
        _media_type: MediaType,
        _dir: BusDirection,
        _index: i32,
        _state: TBool,
    ) -> tresult {
        kResultOk
    }

    unsafe fn setActive(&self, _state: TBool) -> tresult {
        kResultOk
    }

    unsafe fn setState(&self, s: *mut IBStream) -> tresult {
        let Some(v) = read_state(s) else {
            return kResultFalse;
        };
        let stream = ComRef::from_raw(s).unwrap();
        let mut n = 0u32;
        if stream.read((&mut n as *mut u32).cast(), 4, ptr::null_mut()) != kResultOk || n > 16383 {
            return kResultFalse;
        }
        let mut bytes = vec![0u8; n as usize];
        if n > 0 && stream.read(bytes.as_mut_ptr().cast(), n as i32, ptr::null_mut()) != kResultOk {
            return kResultFalse;
        }
        let mut voice = self.voice.lock().unwrap();
        voice.pending = [None; N];
        voice.tone = 0;
        voice.poll = 40;
        voice.refresh = 56;
        voice.engine.restore(bytes);
        for (a, x) in self.values.iter().zip(v) {
            a.store(x.to_bits(), Ordering::Relaxed)
        }
        kResultOk
    }
    unsafe fn getState(&self, s: *mut IBStream) -> tresult {
        let Some(s) = ComRef::from_raw(s) else {
            return kResultFalse;
        };
        let voice = self.voice.lock().unwrap();
        let mut bytes = voice.engine.save();
        let mut v = self.values.each_ref().map(|a| a.load(Ordering::Relaxed));
        if s.write(v.as_mut_ptr().cast(), (N * 8) as i32, ptr::null_mut()) != kResultOk {
            return kResultFalse;
        }
        let mut n = bytes.len() as u32;
        if s.write((&mut n as *mut u32).cast(), 4, ptr::null_mut()) != kResultOk {
            return kResultFalse;
        }
        if n == 0 {
            kResultOk
        } else {
            s.write(bytes.as_mut_ptr().cast(), n as i32, ptr::null_mut())
        }
    }
}
impl IAudioProcessorTrait for Processor {
    unsafe fn setBusArrangements(
        &self,
        _inputs: *mut SpeakerArrangement,
        num_ins: i32,
        outputs: *mut SpeakerArrangement,
        num_outs: i32,
    ) -> tresult {
        if num_ins != 0 || num_outs != 1 {
            return kResultFalse;
        }

        if *outputs != SpeakerArr::kStereo {
            return kResultFalse;
        }

        kResultTrue
    }

    unsafe fn getBusArrangement(
        &self,
        dir: BusDirection,
        index: i32,
        arr: *mut SpeakerArrangement,
    ) -> tresult {
        if dir != 1 || index != 0 {
            return kInvalidArgument;
        }
        *arr = SpeakerArr::kStereo;
        kResultOk
    }
    unsafe fn canProcessSampleSize(&self, symbolic_sample_size: i32) -> tresult {
        match symbolic_sample_size as SymbolicSampleSizes {
            SymbolicSampleSizes_::kSample32 => kResultOk as i32,
            SymbolicSampleSizes_::kSample64 => kNotImplemented as i32,
            _ => kInvalidArgument,
        }
    }

    unsafe fn getLatencySamples(&self) -> u32 {
        1
    }
    unsafe fn setupProcessing(&self, p: *mut ProcessSetup) -> tresult {
        if !matches!((*p).sampleRate, 44100.0 | 48000.0 | 88200.0 | 96000.0)
            || (*p).symbolicSampleSize != 0
        {
            return kResultFalse;
        }
        let mut v = self.voice.lock().unwrap();
        v.rate = (*p).sampleRate;
        v.engine.block((*p).maxSamplesPerBlock);
        kResultOk
    }
    unsafe fn setProcessing(&self, state: TBool) -> tresult {
        if state == 0 {
            let mut v = self.voice.lock().unwrap();
            v.engine.midi(&[176, 123, 0]);
            v.phase = 1.;
            v.next = [0.; 2];
        }
        kResultOk
    }
    unsafe fn process(&self, data: *mut ProcessData) -> tresult {
        let d = &*data;
        engine::jv_process_mode(d.processMode == 2);
        let mut v = self.voice.lock().unwrap();
        let mut changes = [None; SHARED_END + 1];
        if let Some(c) = ComRef::from_raw(d.inputParameterChanges) {
            for i in 0..c.getParameterCount() {
                if let Some(q) = ComRef::from_raw(c.getParameterData(i)) {
                    let id = q.getParameterId() as usize;
                    let n = q.getPointCount();
                    let mut x = 0.;
                    let mut offset = 0;
                    if id <= SELECT
                        && n > 0
                        && q.getPoint(n - 1, &mut offset, &mut x) == kResultOk
                        && x.is_finite()
                    {
                        changes[id] = Some(x.clamp(0., 1.));
                    }
                }
            }
        }
        if let Some(x) = changes[SELECT] {
            let tone = SELECTOR.plain(x) as usize;
            if tone != v.tone {
                v.tone = tone;
                v.poll = 40;
                v.refresh = 56;
            }
        }
        for (i, x) in changes.into_iter().take(SHARED_END).enumerate() {
            let i = route(i, v.tone);
            if let Some(x) = x {
                let old = f64::from_bits(self.values[i].load(Ordering::Relaxed));
                if SPECS[i].plain(old) != SPECS[i].plain(x) {
                    v.pending[i] = Some(x);
                    self.values[i].store(x.to_bits(), Ordering::Relaxed)
                }
            }
        }
        if v.engine.update() {
            for i in 0..N {
                if let Some(x) = v.pending[i].take() {
                    v.engine.change(i, x);
                }
            }
            // Spread the emulator readback across audio blocks. Patch loads rewrite all tones.
            if let Some(c) = ComRef::from_raw(d.outputParameterChanges) {
                for _ in 0..8 {
                    let host = v.poll;
                    v.poll = (host + 1) % SHARED_END;
                    let force = v.refresh > 0 && host >= 40;
                    if force {
                        v.refresh -= 1;
                    }
                    let i = route(host, v.tone);
                    if let Some(x) = v.engine.value(i) {
                        let old = f64::from_bits(self.values[i].load(Ordering::Relaxed));
                        if force || SPECS[i].plain(old) != SPECS[i].plain(x) {
                            let mut idx = 0;
                            if let Some(q) =
                                ComRef::from_raw(c.addParameterData(&(host as u32), &mut idx))
                            {
                                if q.addPoint(0, x, &mut idx) == kResultOk {
                                    self.values[i].store(x.to_bits(), Ordering::Relaxed);
                                }
                            }
                        }
                    }
                }
            }
        }
        if d.numOutputs == 0 || d.numSamples <= 0 {
            return kResultOk;
        }
        let out = &mut *d.outputs;
        if out.numChannels != 2 || d.symbolicSampleSize != 0 {
            return kResultFalse;
        }
        out.silenceFlags = 0;
        let ptrs = out.__field0.channelBuffers32;
        let n = d.numSamples as usize;
        let l = std::slice::from_raw_parts_mut(*ptrs, n);
        let r = std::slice::from_raw_parts_mut(*ptrs.add(1), n);
        let mut start = 0;
        if let Some(events) = ComRef::from_raw(d.inputEvents) {
            for i in 0..events.getEventCount() {
                let mut e: Event = std::mem::zeroed();
                if events.getEvent(i, &mut e) != kResultOk {
                    continue;
                }
                let end = (e.sampleOffset.clamp(0, d.numSamples) as usize).max(start);
                v.render(&mut l[start..end], &mut r[start..end]);
                start = end;
                match e.r#type {
                    0 => v.engine.midi(&[
                        144,
                        e.__field0.noteOn.pitch as u8,
                        (e.__field0.noteOn.velocity * 127.0).round().clamp(1., 127.) as u8,
                    ]),
                    1 => v.engine.midi(&[128, e.__field0.noteOff.pitch as u8, 0]),
                    _ => {}
                }
            }
        }
        v.render(&mut l[start..], &mut r[start..]);
        kResultOk
    }
    unsafe fn getTailSamples(&self) -> u32 {
        u32::MAX
    }
}
impl IProcessContextRequirementsTrait for Processor {
    unsafe fn getProcessContextRequirements(&self) -> u32 {
        0
    }
}

struct Controller {
    selector: Cell<f64>,
    patches: Result<Vec<Vec<String>>, String>,
    values: [Cell<f64>; N],
}

impl Class for Controller {
    type Interfaces = (IEditController, IMidiMapping);
}
impl IMidiMappingTrait for Controller {
    unsafe fn getMidiControllerAssignment(
        &self,
        bus: i32,
        _: i16,
        cc: CtrlNumber,
        id: *mut ParamID,
    ) -> tresult {
        if bus != 0 {
            return kResultFalse;
        }
        let key = match cc {
            1 => "mod_wheel",
            64 => "sustain",
            20..=35 => {
                *id = [8, 9, 10, 11, 12, 13, 14, 15, 2, 3, 24, 28, 17, 21, 32, 16]
                    [(cc - 20) as usize];
                return kResultOk;
            }
            129 => "pitch",
            _ => return kResultFalse,
        };
        if let Some(i) = SPECS.iter().position(|p| p.key == key) {
            *id = i as u32;
            kResultOk
        } else {
            kResultFalse
        }
    }
}

impl Controller {
    const CID: TUID = uid(0x880C7B02, 0xEE0A4A2D, 0x80F50D14, 0x13D2EAA0);

    fn new() -> Controller {
        Controller {
            selector: Cell::new(0.),
            values: DEFAULTS.map(Cell::new),
            patches: engine::patches(),
        }
    }
}

impl IPluginBaseTrait for Controller {
    unsafe fn initialize(&self, _context: *mut FUnknown) -> tresult {
        kResultOk
    }

    unsafe fn terminate(&self) -> tresult {
        kResultOk
    }
}

impl IEditControllerTrait for Controller {
    unsafe fn setComponentState(&self, s: *mut IBStream) -> tresult {
        let Some(v) = read_state(s) else {
            return kResultFalse;
        };
        self.selector.set(0.);
        for (a, x) in self.values.iter().zip(v) {
            a.set(x)
        }
        kResultOk
    }
    unsafe fn setState(&self, _: *mut IBStream) -> tresult {
        kNotImplemented
    }
    unsafe fn getState(&self, _: *mut IBStream) -> tresult {
        kNotImplemented
    }
    unsafe fn getParameterCount(&self) -> i32 {
        SHARED_END as i32 + 1
    }
    unsafe fn getParameterInfo(&self, i: i32, info: *mut ParameterInfo) -> tresult {
        if i < 0 || i > SHARED_END as i32 {
            return kInvalidArgument;
        }
        let Some(p) = spec(i as usize) else {
            return kInvalidArgument;
        };
        let a = &mut *info;
        a.id = i as u32;
        copy_wstring(p.name, &mut a.title);
        copy_wstring(p.name, &mut a.shortTitle);
        a.units[0] = 0;
        a.stepCount = p.steps();
        a.unitId = 0;
        a.flags = 1;
        a.defaultNormalizedValue = if i as usize == SELECT {
            0.
        } else {
            DEFAULTS[i as usize]
        };
        kResultOk
    }
    unsafe fn getParamStringByValue(&self, id: u32, x: f64, s: *mut String128) -> tresult {
        let Some(p) = spec(id as usize) else {
            return kInvalidArgument;
        };
        let v = p.plain(x);
        let t = if id == 1 {
            match &self.patches {
                Ok(banks) => {
                    let b = SPECS[0].plain(self.values[0].get()) as usize;
                    banks
                        .get(b)
                        .and_then(|row| row.get(v as usize))
                        .cloned()
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| "---".to_owned())
                }
                Err(e) => e.clone(),
            }
        } else if id == 0 && self.patches.is_err() {
            "ROM missing".to_owned()
        } else if id == 0 && self.patches.as_ref().is_ok_and(|rows| {
            let row = &rows[v as usize];
            row.len() == 1 && row[0] == "Unavailable"
        }) {
            "Not installed".to_owned()
        } else if let Some(label) = p.options.get(v as usize) {
            label.to_string()
        } else if p.steps() > 0 {
            format!("{v:.0}")
        } else {
            format!("{v:.2}")
        };
        copy_wstring(&t, &mut *s);
        kResultOk
    }
    unsafe fn getParamValueByString(&self, _: u32, _: *mut TChar, _: *mut f64) -> tresult {
        kResultFalse
    }
    unsafe fn normalizedParamToPlain(&self, id: u32, x: f64) -> f64 {
        spec(id as usize).map_or(0., |p| p.plain(x))
    }
    unsafe fn plainParamToNormalized(&self, id: u32, x: f64) -> f64 {
        spec(id as usize).map_or(0., |p| ((x - p.lo) / (p.hi - p.lo)).clamp(0., 1.))
    }
    unsafe fn getParamNormalized(&self, id: u32) -> f64 {
        if id as usize == SELECT {
            return self.selector.get();
        }
        self.values
            .get(route(
                id as usize,
                SELECTOR.plain(self.selector.get()) as usize,
            ))
            .map_or(0., Cell::get)
    }
    unsafe fn setParamNormalized(&self, id: u32, x: f64) -> tresult {
        if id as usize == SELECT {
            self.selector.set(x.clamp(0., 1.));
            return kResultOk;
        }
        let Some(a) = self.values.get(route(
            id as usize,
            SELECTOR.plain(self.selector.get()) as usize,
        )) else {
            return kInvalidArgument;
        };
        a.set(x.clamp(0., 1.));
        kResultOk
    }
    unsafe fn setComponentHandler(&self, _handler: *mut IComponentHandler) -> tresult {
        kResultOk
    }

    unsafe fn createView(&self, _name: *const c_char) -> *mut IPlugView {
        ptr::null_mut()
    }
}

struct Factory {}

impl Class for Factory {
    type Interfaces = (IPluginFactory2,);
}

impl IPluginFactory2Trait for Factory {
    unsafe fn getClassInfo2(&self, i: i32, a: *mut PClassInfo2) -> tresult {
        let mut b = std::mem::zeroed();
        if self.getClassInfo(i, &mut b) != kResultOk {
            return kInvalidArgument;
        }
        let a = &mut *a;
        a.cid = b.cid;
        a.name = b.name;
        a.category = b.category;
        a.cardinality = b.cardinality;
        a.classFlags = 0;
        copy_cstring(
            if i == 0 { "Instrument|Synth" } else { "" },
            &mut a.subCategories,
        );
        copy_cstring("CreativeCave", &mut a.vendor);
        copy_cstring("0.3.2", &mut a.version);
        copy_cstring("VST 3", &mut a.sdkVersion);
        kResultOk
    }
}
impl IPluginFactoryTrait for Factory {
    unsafe fn getFactoryInfo(&self, info: *mut PFactoryInfo) -> tresult {
        let info = &mut *info;

        copy_cstring("CreativeCave", &mut info.vendor);
        copy_cstring("https://github.com/sd88me/mpc-vst-jv880", &mut info.url);
        copy_cstring("", &mut info.email);
        info.flags = PFactoryInfo_::FactoryFlags_::kUnicode as int32;

        kResultOk
    }

    unsafe fn countClasses(&self) -> i32 {
        2
    }

    unsafe fn getClassInfo(&self, index: i32, info: *mut PClassInfo) -> tresult {
        match index {
            0 => {
                let info = &mut *info;
                info.cid = Processor::CID;
                info.cardinality = PClassInfo_::ClassCardinality_::kManyInstances as int32;
                copy_cstring("Audio Module Class", &mut info.category);
                copy_cstring(PLUGIN_NAME, &mut info.name);

                kResultOk
            }
            1 => {
                let info = &mut *info;
                info.cid = Controller::CID;
                info.cardinality = PClassInfo_::ClassCardinality_::kManyInstances as int32;
                copy_cstring("Component Controller Class", &mut info.category);
                copy_cstring(PLUGIN_NAME, &mut info.name);

                kResultOk
            }
            _ => kInvalidArgument,
        }
    }

    unsafe fn createInstance(
        &self,
        cid: FIDString,
        iid: FIDString,
        obj: *mut *mut c_void,
    ) -> tresult {
        let instance = match *(cid as *const TUID) {
            Processor::CID => Some(
                ComWrapper::new(Processor::new())
                    .to_com_ptr::<FUnknown>()
                    .unwrap(),
            ),
            Controller::CID => Some(
                ComWrapper::new(Controller::new())
                    .to_com_ptr::<FUnknown>()
                    .unwrap(),
            ),
            _ => None,
        };

        if let Some(instance) = instance {
            let ptr = instance.as_ptr();
            ((*(*ptr).vtbl).queryInterface)(ptr, iid as *mut TUID, obj)
        } else {
            kInvalidArgument
        }
    }
}

#[cfg(target_os = "windows")]
#[no_mangle]
extern "system" fn InitDll() -> bool {
    true
}

#[cfg(target_os = "windows")]
#[no_mangle]
extern "system" fn ExitDll() -> bool {
    true
}

#[cfg(target_os = "macos")]
#[no_mangle]
extern "system" fn BundleEntry(_bundle_ref: *mut c_void) -> bool {
    true
}

#[cfg(target_os = "macos")]
#[no_mangle]
extern "system" fn BundleExit() -> bool {
    true
}

#[cfg(target_os = "linux")]
#[no_mangle]
extern "system" fn ModuleEntry(_library_handle: *mut c_void) -> bool {
    true
}

#[cfg(target_os = "linux")]
#[no_mangle]
extern "system" fn ModuleExit() -> bool {
    true
}

#[no_mangle]
extern "system" fn GetPluginFactory() -> *mut IPluginFactory {
    ComWrapper::new(Factory {})
        .to_com_ptr::<IPluginFactory>()
        .unwrap()
        .into_raw()
}
