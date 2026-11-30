//! XInput beside Windows.Gaming.Input (clone; the original reads its pads
//! through DirectInput 8 only). XInput devices (Xbox pads and the virtual
//! pads of Steam Input, 28DE:11FF) are read through XInput slots 0–3, the
//! path such virtual pads are made for; Windows.Gaming.Input (gilrs) keeps
//! every other device (wheels, PlayStation and Switch pads, generic pads).
//! A device both list is attached once, through XInput: a Windows.Gaming.Input
//! pad with the vendor / product id of a connected XInput slot is left out,
//! one for each such slot (Steam's virtual pads all share 28DE:11FF).
//!
//! An empty slot is asked again only every [`RECHECK`] (XInputGetState is
//! slow on an empty slot). A slot's ids come from XInputGetCapabilitiesEx
//! (xinput1_4 ordinal 108), else an Xbox 360 pad's (045E:028E) is assumed.
//! The profile GUID of an XInput pad is made from its ids and slot
//! ([`uuid`]); Windows.Gaming.Input gave every Xbox-class pad the nil GUID,
//! which [`super::worker::PadInfo::legacy_uuid`] names so that a map saved
//! under it carries over.

use super::extras::PadInputs;
use super::host::Btn;
use super::worker::{Backend, FfKey, Note, PadInfo};
use std::time::{Duration, Instant};

/// XInput's slots.
pub const SLOTS: u8 = 4;
/// The reader's pad ids of the XInput slots start here (below: gilrs's).
pub const ID_BASE: usize = 1 << 16;
/// How often an empty slot is asked again.
pub const RECHECK: Duration = Duration::from_secs(1);
/// The ids assumed when XInputGetCapabilitiesEx gives none.
pub const FALLBACK_IDS: (u16, u16) = (0x045E, 0x028E);
/// Steam Input's virtual pad.
pub const STEAM_VIRTUAL: (u16, u16) = (0x28DE, 0x11FF);

/// One XINPUT_STATE.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct XPad {
    pub packet: u32,
    /// wButtons (XINPUT_GAMEPAD_*).
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}

/// Where the slots are read (XInput's DLL, or a test's fake).
pub trait Slots {
    /// The slot's state, None when nothing is connected there.
    fn state(&mut self, slot: u8) -> Option<XPad>;
    /// The slot's vendor / product id, if XInput tells them.
    fn ids(&mut self, slot: u8) -> Option<(u16, u16)>;
    /// The slot's motors (left: strong, right: weak).
    fn rumble(&mut self, _slot: u8, _strong: u16, _weak: u16) {}
}

const BUTTONS: [(u16, Btn); 14] = [
    (0x0001, Btn::Up),
    (0x0002, Btn::Down),
    (0x0004, Btn::Left),
    (0x0008, Btn::Right),
    (0x0010, Btn::Start),
    (0x0020, Btn::Select),
    (0x0040, Btn::L3),
    (0x0080, Btn::R3),
    (0x0100, Btn::L1),
    (0x0200, Btn::R1),
    (0x1000, Btn::South),
    (0x2000, Btn::East),
    (0x4000, Btn::West),
    (0x8000, Btn::North),
];

/// A trigger counts as the L2 / R2 button from here (gilrs's threshold).
const TRIGGER_PRESS: f32 = 0.75;

/// A slot's state as the pad inputs gilrs gives (sticks ±1 with y up
/// positive, triggers 0..1).
pub fn inputs(x: &XPad) -> PadInputs {
    let s = |v: i16| (f32::from(v) / 32767.0).clamp(-1.0, 1.0);
    let mut i = PadInputs { sticks: [s(x.lx), s(x.ly), s(x.rx), s(x.ry)], ..Default::default() };
    i.triggers = [f32::from(x.lt) / 255.0, f32::from(x.rt) / 255.0];
    for (bit, b) in BUTTONS {
        i.buttons[b as usize] = x.buttons & bit != 0;
    }
    i.buttons[Btn::L2 as usize] = i.triggers[0] >= TRIGGER_PRESS;
    i.buttons[Btn::R2 as usize] = i.triggers[1] >= TRIGGER_PRESS;
    i
}

/// An XInput pad's profile GUID: its ids and slot (stable while it stays
/// in that slot; never the nil GUID).
pub fn uuid(vid: u16, pid: u16, slot: u8) -> [u8; 16] {
    let [v0, v1] = vid.to_le_bytes();
    let [p0, p1] = pid.to_le_bytes();
    [0x03, 0, 0, 0, v0, v1, 0, 0, p0, p1, 0, 0, b'X', b'I', slot, 0]
}

/// The pad an XInput slot shows.
pub fn pad_info(slot: u8, ids: Option<(u16, u16)>) -> PadInfo {
    let (vid, pid) = ids.unwrap_or(FALLBACK_IDS);
    let steam = (vid, pid) == STEAM_VIRTUAL;
    let name = if steam { "Steam Virtual Gamepad".to_string() } else { "Xbox Controller".to_string() };
    let how = if steam {
        "Steam virtual pad"
    } else if ids.is_none() {
        "ids assumed"
    } else {
        "Xbox-class pad"
    };
    PadInfo {
        id: ID_BASE + usize::from(slot),
        uuid: uuid(vid, pid, slot),
        legacy_uuid: Some([0; 16]),
        name,
        vid,
        pid,
        standard: !super::host::legacy_product(vid, pid),
        ff: FfKey::None,
        path: format!("XInput slot {slot} ({how})"),
    }
}

/// A connected slot.
pub struct Slot {
    pub info: PadInfo,
    /// The ids came from XInput (not [`FALLBACK_IDS`]).
    pub known_ids: bool,
    pub inputs: PadInputs,
    /// The inputs of the poll before (for presses and releases).
    pub prev: PadInputs,
}

/// What a poll of the slots changed.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotChange {
    Connected(PadInfo),
    /// The pad id that went.
    Disconnected(usize),
}

/// The XInput slots, polled (an empty slot only every [`RECHECK`]): the
/// game's reader thread ([`Merged`]) and the launcher share it.
pub struct SlotReader {
    slots: Box<dyn Slots>,
    xi: [Option<Slot>; SLOTS as usize],
    next_check: [Option<Instant>; SLOTS as usize],
}

impl SlotReader {
    pub fn new(slots: Box<dyn Slots>) -> SlotReader {
        SlotReader { slots, xi: Default::default(), next_check: [None; SLOTS as usize] }
    }

    /// XInput's own slots, if its DLL loads (Windows).
    pub fn system() -> Option<SlotReader> {
        #[cfg(windows)]
        return dll::Dll::load().map(|d| SlotReader::new(Box::new(d)));
        #[cfg(not(windows))]
        None
    }

    /// Reads the slots at `now`: the pads that came and went.
    pub fn poll(&mut self, now: Instant) -> Vec<SlotChange> {
        let mut out = Vec::new();
        for s in 0..SLOTS {
            let i = usize::from(s);
            if self.xi[i].is_none() && self.next_check[i].is_some_and(|t| now < t) {
                continue;
            }
            match self.slots.state(s) {
                Some(x) => {
                    let slot = match &mut self.xi[i] {
                        Some(slot) => slot,
                        none => {
                            let ids = self.slots.ids(s);
                            let info = pad_info(s, ids);
                            out.push(SlotChange::Connected(info.clone()));
                            none.insert(Slot {
                                info,
                                known_ids: ids.is_some(),
                                inputs: PadInputs::default(),
                                prev: PadInputs::default(),
                            })
                        }
                    };
                    slot.prev = slot.inputs;
                    slot.inputs = inputs(&x);
                }
                None => {
                    if let Some(slot) = self.xi[i].take() {
                        out.push(SlotChange::Disconnected(slot.info.id));
                    }
                    self.next_check[i] = Some(now + RECHECK);
                }
            }
        }
        out
    }

    /// The connected slots.
    pub fn pads(&self) -> impl Iterator<Item = &Slot> {
        self.xi.iter().flatten()
    }

    /// Pad `id`'s motors (0..1), if it is an XInput pad.
    pub fn rumble(&mut self, id: usize, strong: f32, weak: f32) -> bool {
        let Some(slot) = id.checked_sub(ID_BASE).and_then(|s| u8::try_from(s).ok()).filter(|s| *s < SLOTS) else {
            return false;
        };
        let m = |v: f32| (v.clamp(0.0, 1.0) * 65535.0).round() as u16;
        self.slots.rumble(slot, m(strong), m(weak));
        true
    }

    /// The other backend's pads (id, vendor, product) the connected slots
    /// stand for ([`hidden`]).
    pub fn hidden(&self, others: &[(usize, u16, u16)]) -> Vec<usize> {
        let slots: Vec<_> = self.pads().map(|s| (s.info.vid, s.info.pid, s.known_ids)).collect();
        hidden(others, &slots)
    }
}

/// The Windows.Gaming.Input pads (id, vendor, product) left out because an
/// XInput slot (vendor, product, ids known) reads the same device: one per
/// slot with the same ids (a slot with assumed ids takes an Xbox-class
/// pad, vendor 045E or Steam's virtual pad).
pub fn hidden(wgi: &[(usize, u16, u16)], slots: &[(u16, u16, bool)]) -> Vec<usize> {
    let mut out = Vec::new();
    for &(vid, pid, known) in slots {
        let free = |p: &&(usize, u16, u16)| !out.contains(&p.0);
        let xbox = |p: &&(usize, u16, u16)| p.1 == 0x045E || (p.1, p.2) == STEAM_VIRTUAL;
        let pick = wgi
            .iter()
            .filter(free)
            .find(|p| (p.1, p.2) == (vid, pid))
            .or_else(|| if known { None } else { wgi.iter().filter(free).find(xbox) });
        if let Some(p) = pick {
            out.push(p.0);
        }
    }
    out
}

/// A pad's presses, releases and stick moves between two polls (the
/// launcher's events for an XInput pad).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputEvent {
    Button(Btn, bool),
    /// Stick axis (left x, left y, right x, right y; y up positive).
    Stick(usize, f32),
}

pub fn input_events(prev: &PadInputs, now: &PadInputs, out: &mut Vec<InputEvent>) {
    for b in Btn::ALL {
        let (was, is) = (prev.buttons[b as usize], now.buttons[b as usize]);
        if was != is {
            out.push(InputEvent::Button(b, is));
        }
    }
    for (a, (&was, &is)) in prev.sticks.iter().zip(&now.sticks).enumerate() {
        if was != is {
            out.push(InputEvent::Stick(a, is));
        }
    }
}

/// gilrs (Windows.Gaming.Input) and the XInput slots as one backend.
pub struct Merged {
    wgi: Option<Box<dyn Backend>>,
    reader: SlotReader,
    /// The Windows.Gaming.Input pads connected (shown or left out).
    wgi_pads: Vec<PadInfo>,
    /// The pads reported connected.
    reported: Vec<usize>,
    buf: Vec<Note>,
    read_buf: Vec<(usize, PadInputs)>,
}

impl Merged {
    pub fn new(wgi: Option<Box<dyn Backend>>, slots: Box<dyn Slots>) -> Merged {
        Merged {
            wgi,
            reader: SlotReader::new(slots),
            wgi_pads: Vec::new(),
            reported: Vec::new(),
            buf: Vec::new(),
            read_buf: Vec::new(),
        }
    }

    fn visible(&self) -> Vec<PadInfo> {
        let others: Vec<_> = self.wgi_pads.iter().map(|p| (p.id, p.vid, p.pid)).collect();
        let hidden = self.reader.hidden(&others);
        let mut v: Vec<PadInfo> = self.reader.pads().map(|s| s.info.clone()).collect();
        v.extend(self.wgi_pads.iter().filter(|p| !hidden.contains(&p.id)).cloned());
        v
    }
}

impl Backend for Merged {
    fn step(&mut self, wait: Duration, notes: &mut Vec<Note>) {
        if let Some(w) = self.wgi.as_mut() {
            w.step(wait, &mut self.buf);
        } else {
            std::thread::sleep(wait);
        }
        for n in self.buf.drain(..) {
            match n {
                Note::Connected(p) => {
                    self.wgi_pads.retain(|e| e.id != p.id);
                    self.wgi_pads.push(p);
                }
                Note::Disconnected(id) => self.wgi_pads.retain(|e| e.id != id),
            }
        }
        self.reader.poll(Instant::now());
        let now = self.visible();
        for id in self.reported.clone() {
            if !now.iter().any(|p| p.id == id) {
                notes.push(Note::Disconnected(id));
                self.reported.retain(|e| *e != id);
            }
        }
        for p in now {
            if !self.reported.contains(&p.id) {
                self.reported.push(p.id);
                notes.push(Note::Connected(p));
            }
        }
    }

    fn read(&mut self, out: &mut Vec<(usize, PadInputs)>) {
        if let Some(w) = self.wgi.as_mut() {
            self.read_buf.clear();
            w.read(&mut self.read_buf);
            out.extend(self.read_buf.iter().filter(|(id, _)| self.reported.contains(id)).copied());
        }
        for s in self.reader.pads() {
            out.push((s.info.id, s.inputs));
        }
    }

    fn rumble(&mut self, id: usize, strong: f32, weak: f32) {
        if !self.reader.rumble(id, strong, weak)
            && let Some(w) = self.wgi.as_mut()
        {
            w.rumble(id, strong, weak);
        }
    }
}

/// XInput's DLL (xinput1_4, else xinput9_1_0), loaded at run time.
#[cfg(windows)]
pub mod dll {
    use super::*;
    use windows::Win32::Foundation::HMODULE;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
    use windows::Win32::UI::Input::XboxController::{XINPUT_CAPABILITIES, XINPUT_STATE, XINPUT_VIBRATION};
    use windows::core::{PCSTR, w};

    /// XINPUT_CAPABILITIES_EX (xinput1_4's, as SDL declares it).
    #[repr(C)]
    #[derive(Default)]
    struct CapsEx {
        caps: XINPUT_CAPABILITIES,
        vendor: u16,
        product: u16,
        version: u16,
        unknown1: u16,
        unknown2: u32,
    }

    type GetState = unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32;
    type SetState = unsafe extern "system" fn(u32, *mut XINPUT_VIBRATION) -> u32;
    type GetCapsEx = unsafe extern "system" fn(u32, u32, u32, *mut CapsEx) -> u32;

    pub struct Dll {
        get_state: GetState,
        set_state: Option<SetState>,
        caps_ex: Option<GetCapsEx>,
    }

    impl Dll {
        pub fn load() -> Option<Dll> {
            // SAFETY: plain Win32 loader calls; the procedures' signatures
            // are XInput's (xinput.h; ordinal 108 as SDL calls it).
            unsafe {
                let lib: HMODULE =
                    LoadLibraryW(w!("xinput1_4.dll")).or_else(|_| LoadLibraryW(w!("xinput9_1_0.dll"))).ok()?;
                let get_state = GetProcAddress(lib, PCSTR(c"XInputGetState".as_ptr().cast()))?;
                let set_state = GetProcAddress(lib, PCSTR(c"XInputSetState".as_ptr().cast()));
                let caps_ex = GetProcAddress(lib, PCSTR(108usize as *const u8));
                Some(Dll {
                    get_state: std::mem::transmute::<unsafe extern "system" fn() -> isize, GetState>(get_state),
                    set_state: set_state
                        .map(|f| std::mem::transmute::<unsafe extern "system" fn() -> isize, SetState>(f)),
                    caps_ex: caps_ex.map(|f| std::mem::transmute::<unsafe extern "system" fn() -> isize, GetCapsEx>(f)),
                })
            }
        }
    }

    impl Slots for Dll {
        fn state(&mut self, slot: u8) -> Option<XPad> {
            let mut s = XINPUT_STATE::default();
            // SAFETY: XInputGetState with our out structure.
            if unsafe { (self.get_state)(u32::from(slot), &mut s) } != 0 {
                return None;
            }
            let g = s.Gamepad;
            Some(XPad {
                packet: s.dwPacketNumber,
                buttons: g.wButtons.0,
                lt: g.bLeftTrigger,
                rt: g.bRightTrigger,
                lx: g.sThumbLX,
                ly: g.sThumbLY,
                rx: g.sThumbRX,
                ry: g.sThumbRY,
            })
        }

        fn ids(&mut self, slot: u8) -> Option<(u16, u16)> {
            let f = self.caps_ex?;
            let mut c = CapsEx::default();
            // SAFETY: XInputGetCapabilitiesEx(1, slot, 0, out), as SDL calls it.
            (unsafe { f(1, u32::from(slot), 0, &mut c) } == 0 && c.vendor != 0).then_some((c.vendor, c.product))
        }

        fn rumble(&mut self, slot: u8, strong: u16, weak: u16) {
            if let Some(f) = self.set_state {
                let mut v = XINPUT_VIBRATION { wLeftMotorSpeed: strong, wRightMotorSpeed: weak };
                // SAFETY: XInputSetState with our structure.
                unsafe { f(u32::from(slot), &mut v) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// Fake slots: what each slot holds, and the rumble asked.
    #[derive(Default)]
    struct Fake {
        pads: Arc<Mutex<[Option<(XPad, Option<(u16, u16)>)>; 4]>>,
        asked: Arc<Mutex<Vec<u8>>>,
        rumble: Arc<Mutex<Vec<(u8, u16, u16)>>>,
    }

    impl Slots for Fake {
        fn state(&mut self, slot: u8) -> Option<XPad> {
            self.asked.lock().unwrap().push(slot);
            self.pads.lock().unwrap()[usize::from(slot)].map(|p| p.0)
        }
        fn ids(&mut self, slot: u8) -> Option<(u16, u16)> {
            self.pads.lock().unwrap()[usize::from(slot)].and_then(|p| p.1)
        }
        fn rumble(&mut self, slot: u8, strong: u16, weak: u16) {
            self.rumble.lock().unwrap().push((slot, strong, weak));
        }
    }

    /// A fake Windows.Gaming.Input: its pads (silent) and inputs.
    struct Wgi {
        pads: Arc<Mutex<Vec<PadInfo>>>,
        shown: Vec<usize>,
    }

    impl Backend for Wgi {
        fn step(&mut self, _: Duration, notes: &mut Vec<Note>) {
            let pads = self.pads.lock().unwrap().clone();
            for id in self.shown.clone() {
                if !pads.iter().any(|p| p.id == id) {
                    notes.push(Note::Disconnected(id));
                    self.shown.retain(|e| *e != id);
                }
            }
            for p in pads {
                if !self.shown.contains(&p.id) {
                    self.shown.push(p.id);
                    notes.push(Note::Connected(p));
                }
            }
        }
        fn read(&mut self, out: &mut Vec<(usize, PadInputs)>) {
            out.extend(self.shown.iter().map(|&id| (id, PadInputs::default())));
        }
    }

    fn wgi_pad(id: usize, vid: u16, pid: u16) -> PadInfo {
        PadInfo {
            id,
            uuid: [0; 16],
            legacy_uuid: None,
            name: format!("WGI {id}"),
            vid,
            pid,
            standard: true,
            ff: FfKey::VidPid(vid, pid),
            path: "Windows.Gaming.Input".into(),
        }
    }

    fn connected(notes: &[Note]) -> Vec<usize> {
        notes.iter().filter_map(|n| if let Note::Connected(p) = n { Some(p.id) } else { None }).collect()
    }

    #[test]
    fn xinput_state_as_pad_inputs() {
        let i = inputs(&XPad {
            buttons: 0x1000 | 0x0001 | 0x0100,
            lt: 255,
            rt: 100,
            lx: -32768,
            ly: 32767,
            ..Default::default()
        });
        assert!(i.buttons[Btn::South as usize] && i.buttons[Btn::Up as usize] && i.buttons[Btn::L1 as usize]);
        assert!(!i.buttons[Btn::East as usize] && i.buttons[Btn::L2 as usize] && !i.buttons[Btn::R2 as usize]);
        assert_eq!(i.sticks[0], -1.0);
        assert_eq!(i.sticks[1], 1.0, "y up positive, as gilrs");
        assert_eq!(i.triggers[0], 1.0);
        assert_ne!(uuid(0x28DE, 0x11FF, 0), [0; 16]);
        assert_ne!(uuid(0x28DE, 0x11FF, 0), uuid(0x28DE, 0x11FF, 1));
    }

    /// The slot reader reports a pad's arrival and departure once, and the
    /// presses, releases and stick moves between two polls.
    #[test]
    fn slot_reader_changes_and_events() {
        let slots = Fake::default();
        let pads = slots.pads.clone();
        let mut r = SlotReader::new(Box::new(slots));
        let t = Instant::now();
        assert!(r.poll(t).is_empty());
        pads.lock().unwrap()[3] = Some((XPad { buttons: 0x1000, ..Default::default() }, Some(STEAM_VIRTUAL)));
        assert!(r.poll(t).is_empty(), "an empty slot waits for its recheck");
        let c = r.poll(t + RECHECK);
        assert!(matches!(&c[..], [SlotChange::Connected(p)] if p.id == ID_BASE + 3));
        pads.lock().unwrap()[3] =
            Some((XPad { buttons: 0x0001, ly: -32767, ..Default::default() }, Some(STEAM_VIRTUAL)));
        assert!(r.poll(t + RECHECK).is_empty());
        let s = r.pads().next().unwrap();
        let mut e = Vec::new();
        input_events(&s.prev, &s.inputs, &mut e);
        assert_eq!(
            e,
            [InputEvent::Button(Btn::South, false), InputEvent::Button(Btn::Up, true), InputEvent::Stick(1, -1.0)]
        );
        pads.lock().unwrap()[3] = None;
        assert_eq!(r.poll(t + RECHECK), [SlotChange::Disconnected(ID_BASE + 3)]);
        assert_eq!(r.pads().count(), 0);
    }

    /// Steam's virtual pad is listed by Windows.Gaming.Input and by XInput:
    /// it is attached once, through XInput, with XInput's input; a wheel
    /// and a PlayStation pad stay on Windows.Gaming.Input; rumble reaches
    /// the slot; an unplug and an empty slot's recheck behave.
    #[test]
    fn steam_pad_through_xinput_others_through_wgi() {
        let slots = Fake::default();
        let (pads, asked, rumble) = (slots.pads.clone(), slots.asked.clone(), slots.rumble.clone());
        let steam = XPad { packet: 1, buttons: 0x1000, lx: 16384, ..Default::default() };
        pads.lock().unwrap()[1] = Some((steam, Some(STEAM_VIRTUAL)));
        let wgi_list = Arc::new(Mutex::new(vec![
            wgi_pad(0, 0x28DE, 0x11FF),
            wgi_pad(1, 0x046D, 0xC24F),
            wgi_pad(2, 0x054C, 0x09CC),
        ]));
        let mut m = Merged::new(Some(Box::new(Wgi { pads: wgi_list.clone(), shown: Vec::new() })), Box::new(slots));
        let mut notes = Vec::new();
        m.step(Duration::ZERO, &mut notes);
        let mut ids = connected(&notes);
        ids.sort();
        assert_eq!(ids, [1, 2, ID_BASE + 1], "the wheel, the PlayStation pad and the Steam pad once");
        let Some(Note::Connected(p)) = notes.iter().find(|n| matches!(n, Note::Connected(p) if p.id == ID_BASE + 1))
        else {
            panic!()
        };
        assert_eq!((p.vid, p.pid, p.ff.clone(), p.legacy_uuid), (0x28DE, 0x11FF, FfKey::None, Some([0; 16])));
        assert!(p.path.contains("XInput slot 1") && p.path.contains("Steam virtual pad"), "{}", p.path);
        let mut out = Vec::new();
        m.read(&mut out);
        let (_, i) = out.iter().find(|(id, _)| *id == ID_BASE + 1).expect("the Steam pad's input");
        assert!(i.buttons[Btn::South as usize] && (i.sticks[0] - 0.5).abs() < 1e-3);
        assert!(!out.iter().any(|(id, _)| *id == 0), "the silent Windows.Gaming.Input copy is not read");
        m.rumble(ID_BASE + 1, 1.0, 0.5);
        assert_eq!(*rumble.lock().unwrap(), [(1, 65535, 32768)]);
        // Empty slots are asked again only after RECHECK.
        asked.lock().unwrap().clear();
        notes.clear();
        m.step(Duration::ZERO, &mut notes);
        assert!(notes.is_empty());
        assert_eq!(*asked.lock().unwrap(), [1], "only the connected slot");
        // The Steam pad goes: its XInput pad is gone and the WGI copy
        // stays out once it goes too.
        pads.lock().unwrap()[1] = None;
        wgi_list.lock().unwrap().retain(|p| p.id != 0);
        m.step(Duration::ZERO, &mut notes);
        assert_eq!(notes, [Note::Disconnected(ID_BASE + 1)]);
    }

    /// A slot whose ids XInput does not tell takes an Xbox-class
    /// Windows.Gaming.Input pad's place; a WGI pad of another make stays.
    #[test]
    fn assumed_ids_take_an_xbox_class_pad() {
        let slots = Fake::default();
        slots.pads.lock().unwrap()[0] = Some((XPad::default(), None));
        let wgi_list = Arc::new(Mutex::new(vec![wgi_pad(0, 0x28DE, 0x11FF), wgi_pad(1, 0x054C, 0x09CC)]));
        let mut m = Merged::new(Some(Box::new(Wgi { pads: wgi_list, shown: Vec::new() })), Box::new(slots));
        let mut notes = Vec::new();
        m.step(Duration::ZERO, &mut notes);
        let mut ids = connected(&notes);
        ids.sort();
        assert_eq!(ids, [1, ID_BASE]);
        let Some(Note::Connected(p)) = notes.iter().find(|n| matches!(n, Note::Connected(p) if p.id == ID_BASE)) else {
            panic!()
        };
        assert_eq!((p.vid, p.pid), FALLBACK_IDS);
    }

    /// A WGI pad first, its XInput slot a step later: the WGI copy is
    /// taken back and the XInput pad attached (start-up order).
    #[test]
    fn a_late_slot_replaces_its_wgi_copy() {
        let slots = Fake::default();
        let pads = slots.pads.clone();
        let wgi_list = Arc::new(Mutex::new(vec![wgi_pad(0, 0x045E, 0x028E)]));
        let mut m = Merged::new(Some(Box::new(Wgi { pads: wgi_list, shown: Vec::new() })), Box::new(slots));
        let mut notes = Vec::new();
        m.step(Duration::ZERO, &mut notes);
        assert_eq!(connected(&notes), [0]);
        pads.lock().unwrap()[2] = Some((XPad::default(), Some((0x045E, 0x028E))));
        // The empty slot is asked again after RECHECK.
        m.reader.next_check = [None; 4];
        notes.clear();
        m.step(Duration::ZERO, &mut notes);
        assert_eq!(notes.first(), Some(&Note::Disconnected(0)));
        assert_eq!(connected(&notes), [ID_BASE + 2]);
    }

    /// No Windows.Gaming.Input at all (Windows Server): an XInput pad is
    /// attached and drives, with a silent first pad out of the way.
    #[test]
    fn an_xinput_only_pad_drives() {
        use crate::pad::{driving, host::Host};
        let slots = Fake::default();
        let pads = slots.pads.clone();
        pads.lock().unwrap()[0] = Some((XPad { lx: 20000, ..Default::default() }, None));
        let make: crate::pad::worker::Make = Box::new(move || Some(Box::new(Merged::new(None, Box::new(slots))) as Box<dyn Backend>));
        let lookup: crate::pad::host::Lookup = Arc::new(|_| None);
        let mut h = Host::with_backend(make, lookup, Duration::from_millis(10));
        let t0 = Instant::now();
        let mut steer = 0.0;
        while t0.elapsed() < Duration::from_secs(5) {
            h.poll(t0.elapsed().as_secs_f32());
            steer = driving(h.held(), h.analog(), false).steer;
            if steer != 0.0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(h.devices.len(), 1);
        assert!(steer != 0.0, "the XInput pad's stick reaches the driving");
    }
}
