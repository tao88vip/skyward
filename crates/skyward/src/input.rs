use skyward_config::Touch as TouchConfig;

#[cfg(target_os = "android")]
use anyhow::{anyhow, Context, Result};
#[cfg(target_os = "android")]
use evdev::raw_stream::RawDevice;
#[cfg(target_os = "android")]
use evdev::{AbsoluteAxisCode, EventSummary, InputEvent, KeyCode, PropType, SynchronizationCode};
#[cfg(target_os = "android")]
use skyward_sys::sleep::Wakeful;
#[cfg(target_os = "android")]
use skyward_ui::app::{Key, Touch};
#[cfg(target_os = "android")]
use skyward_ui::slots::Slots;
#[cfg(target_os = "android")]
use std::collections::HashSet;
#[cfg(target_os = "android")]
use std::ffi::CString;
#[cfg(target_os = "android")]
use std::fs;
#[cfg(target_os = "android")]
use std::io::{self, ErrorKind};
#[cfg(target_os = "android")]
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
#[cfg(target_os = "android")]
use std::path::PathBuf;

/// Map a raw multitouch coordinate `(x, y)` within `(x_range, y_range)` to
/// screen pixels in `(0..=w, 0..=h)` using the configured touch transform.
fn map_point(x: i32, y: i32, x_range: (i32, i32), y_range: (i32, i32), w: f32, h: f32, touch: &TouchConfig) -> (f32, f32) {
    touch.map_position(x, y, x_range, y_range, w, h)
}

/// Whether an input device with `name` is listed among the devices to skip.
fn ignores_device(name: Option<&str>, touch: &TouchConfig) -> bool {
    touch.ignores_device(name)
}

#[cfg(target_os = "android")]
pub enum Event {
    /// A touch and when the panel reported it, on [`monotonic_ms`]'s clock.
    Touch(Touch, u64),
    /// A button going down, or coming back up.
    Key(Key, bool),
}

/// Milliseconds on the monotonic clock, which the touch panel stamps its
/// events with.
#[cfg(target_os = "android")]
pub fn monotonic_ms() -> u64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    let rc = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    assert_eq!(rc, 0, "read the monotonic clock");
    ts.tv_sec as u64 * 1000 + ts.tv_nsec as u64 / 1_000_000
}

#[cfg(target_os = "android")]
fn set_nonblocking(fd: RawFd) -> io::Result<()> {
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(target_os = "android")]
const KEYS: [KeyCode; 4] = [KeyCode::KEY_POWER, KeyCode::KEY_VOLUMEUP, KeyCode::KEY_VOLUMEDOWN, KeyCode::KEY_BACK];

#[cfg(target_os = "android")]
fn key_of(code: KeyCode) -> Option<Key> {
    match code {
        KeyCode::KEY_POWER => Some(Key::Power),
        KeyCode::KEY_VOLUMEUP => Some(Key::VolumeUp),
        KeyCode::KEY_VOLUMEDOWN => Some(Key::VolumeDown),
        KeyCode::KEY_BACK => Some(Key::Back),
        _ => None,
    }
}

/// A device read failed because it was unplugged.
#[cfg(target_os = "android")]
fn gone(e: &io::Error) -> bool {
    e.raw_os_error() == Some(libc::ENODEV)
}

/// Each slot's value of a multitouch axis. The kernel keeps multitouch
/// values per slot, apart from the axis state the ABS queries return, and
/// hands them out through EVIOCGMTSLOTS: the axis code, then one value per
/// slot.
#[cfg(target_os = "android")]
fn slot_values(dev: &RawDevice, axis: AbsoluteAxisCode, slots: usize) -> io::Result<Vec<i32>> {
    let mut buf = vec![0i32; 1 + slots];
    buf[0] = i32::from(axis.0);
    // _IOC(_IOC_READ, 'E', 0x0a, size)
    let request = (2u32 << 30) | (((buf.len() * 4) as u32) << 16) | (u32::from(b'E') << 8) | 0x0a;
    if unsafe { libc::ioctl(dev.as_raw_fd(), request as _, buf.as_mut_ptr()) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(buf.split_off(1))
}

/// The direct-touch panel: every finger it follows, each in a slot of its
/// own (multitouch protocol B).
#[cfg(target_os = "android")]
struct Panel {
    dev: RawDevice,
    path: PathBuf,
    x_range: (i32, i32),
    y_range: (i32, i32),
    touch: TouchConfig,
    slots: Slots,
    /// The kernel dropped events that were not read in time; what arrives
    /// up to the next report is incomplete.
    dropped: bool,
}

#[cfg(target_os = "android")]
impl Panel {
    fn new(path: PathBuf, dev: RawDevice, touch: TouchConfig) -> Result<Self> {
        let mut x_range = None;
        let mut y_range = None;
        let mut slots = 1;
        for (axis, info) in dev.get_absinfo().context("read touch axis ranges")? {
            match axis {
                AbsoluteAxisCode::ABS_MT_POSITION_X => x_range = Some((info.minimum(), info.maximum())),
                AbsoluteAxisCode::ABS_MT_POSITION_Y => y_range = Some((info.minimum(), info.maximum())),
                AbsoluteAxisCode::ABS_MT_SLOT => slots = info.maximum() as usize + 1,
                _ => {}
            }
        }
        let x_range = x_range.ok_or_else(|| anyhow!("touch panel reports no X range"))?;
        let y_range = y_range.ok_or_else(|| anyhow!("touch panel reports no Y range"))?;
        // Stamp events with the clock the UI keeps time by: how fast a
        // finger moved when it lifted is measured from these stamps.
        // EVIOCSCLOCKID: _IOW('E', 0xa0, int)
        let request = (1u32 << 30) | (4u32 << 16) | (u32::from(b'E') << 8) | 0xa0;
        let clock: libc::c_int = libc::CLOCK_MONOTONIC;
        if unsafe { libc::ioctl(dev.as_raw_fd(), request as _, &clock) } < 0 {
            return Err(io::Error::last_os_error()).context("stamp touch events with the monotonic clock");
        }
        set_nonblocking(dev.as_raw_fd()).context("make touch non-blocking")?;
        let (swap_xy, flip_x, flip_y) = (touch.swap_xy, touch.flip_x, touch.flip_y);
        let mut panel = Panel { dev, path, x_range, y_range, touch, slots: Slots::new(slots), dropped: false };
        // The kernel drops a position equal to the one a slot already holds,
        // so a touch landing where the last one lifted carries no position;
        // start from what the panel holds now.
        panel.resync().context("read the touch state")?;
        eprintln!(
            "touch {:?}: x {:?} y {:?}, {slots} slots, slot 0 at {:?}, transform swap_xy={} flip_x={} flip_y={}",
            panel.dev.name().unwrap_or("?"),
            x_range,
            y_range,
            panel.slots.at(0),
            swap_xy,
            flip_x,
            flip_y,
        );
        Ok(panel)
    }

    /// Read the current slot and every slot's finger back from the panel.
    fn resync(&mut self) -> io::Result<()> {
        let count = self.slots.count();
        let current = self.dev.get_abs_state()?[usize::from(AbsoluteAxisCode::ABS_MT_SLOT.0)].value as usize;
        let contacts = slot_values(&self.dev, AbsoluteAxisCode::ABS_MT_TRACKING_ID, count)?;
        let xs = slot_values(&self.dev, AbsoluteAxisCode::ABS_MT_POSITION_X, count)?;
        let ys = slot_values(&self.dev, AbsoluteAxisCode::ABS_MT_POSITION_Y, count)?;
        self.slots.restore(current, &contacts, &xs, &ys);
        Ok(())
    }

    fn read(&mut self, w: f32, h: f32, out: &mut Vec<Event>) -> io::Result<()> {
        let events: Vec<InputEvent> = match self.dev.fetch_events() {
            Ok(events) => events.collect(),
            Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(()),
            Err(e) => return Err(e),
        };
        for e in events {
            match e.destructure() {
                // Skip to the next report and read the state back there.
                EventSummary::Synchronization(_, SynchronizationCode::SYN_DROPPED, _) => self.dropped = true,
                EventSummary::Synchronization(_, SynchronizationCode::SYN_REPORT, _) => {
                    if std::mem::take(&mut self.dropped) {
                        self.resync()?;
                    }
                    let time = e.as_ref().time;
                    let at = time.tv_sec as u64 * 1000 + time.tv_usec as u64 / 1000;
                    let (x_range, y_range, touch) = (self.x_range, self.y_range, &self.touch);
                    let place = |x: i32, y: i32| map_point(x, y, x_range, y_range, w, h, touch);
                    out.extend(self.slots.report(place).into_iter().map(|touch| Event::Touch(touch, at)));
                }
                _ if self.dropped => {}
                EventSummary::AbsoluteAxis(_, AbsoluteAxisCode::ABS_MT_SLOT, v) => self.slots.select(v as usize),
                EventSummary::AbsoluteAxis(_, AbsoluteAxisCode::ABS_MT_TRACKING_ID, v) => self.slots.contact(v),
                EventSummary::AbsoluteAxis(_, AbsoluteAxisCode::ABS_MT_POSITION_X, v) => self.slots.x(v),
                EventSummary::AbsoluteAxis(_, AbsoluteAxisCode::ABS_MT_POSITION_Y, v) => self.slots.y(v),
                _ => {}
            }
        }
        Ok(())
    }
}

/// The touchscreen and the hardware buttons. /dev/input is watched, so a
/// device that shows up later, such as a touch panel whose driver module
/// loads after the UI starts, is picked up when it appears.
#[cfg(target_os = "android")]
pub struct Inputs {
    watch: OwnedFd,
    /// The watch and every device taken in: a touch or a key press keeps
    /// the phone awake until it is read.
    wakeful: Wakeful,
    panel: Option<Panel>,
    buttons: Vec<(PathBuf, RawDevice)>,
    seen: HashSet<PathBuf>,
    /// The touchscreen's configuration: writes, axis transform, and ignored
    /// device names.
    touch: TouchConfig,
    w: f32,
    h: f32,
}

#[cfg(target_os = "android")]
impl Inputs {
    pub fn open(w: u32, h: u32, touch: TouchConfig) -> Result<Self> {
        let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
        if fd < 0 {
            return Err(io::Error::last_os_error()).context("create inotify instance");
        }
        let watch = unsafe { OwnedFd::from_raw_fd(fd) };
        let dir = CString::new("/dev/input")?;
        // IN_ATTRIB too: ueventd sets a node's owner and mode right after
        // creating it, and the node may only open once that is done.
        if unsafe { libc::inotify_add_watch(fd, dir.as_ptr(), libc::IN_CREATE | libc::IN_ATTRIB) } < 0 {
            return Err(io::Error::last_os_error()).context("watch /dev/input");
        }
        let wakeful = Wakeful::new()?;
        wakeful.add(fd)?;
        let mut inputs = Inputs {
            watch,
            wakeful,
            panel: None,
            buttons: Vec::new(),
            seen: HashSet::new(),
            touch,
            w: w as f32,
            h: h as f32,
        };
        inputs.scan()?;
        if inputs.panel.is_none() {
            eprintln!("no touch panel yet; waiting for one to appear under /dev/input");
        }
        Ok(inputs)
    }

    /// Take in the devices under /dev/input not seen before: the first
    /// non-ignored direct multitouch device as the panel, and every
    /// non-ignored device with a power, volume or back key as buttons. A
    /// panel taken in is told what the device description writes to the
    /// touchscreen.
    fn scan(&mut self) -> Result<()> {
        for (path, dev) in evdev::raw_stream::enumerate() {
            if !self.seen.insert(path.clone()) {
                continue;
            }
            let name = dev.name();
            let ignored = ignores_device(name, &self.touch);
            let direct = dev.properties().contains(PropType::DIRECT);
            let mt = dev
                .supported_absolute_axes()
                .is_some_and(|a| a.contains(AbsoluteAxisCode::ABS_MT_POSITION_X) && a.contains(AbsoluteAxisCode::ABS_MT_POSITION_Y));
            let keys = dev.supported_keys().is_some_and(|k| KEYS.iter().any(|c| k.contains(*c)));
            eprintln!("input {}: {:?} direct={direct} multitouch={mt} keys={keys} ignored={ignored}", path.display(), name.unwrap_or("?"));
            if ignored {
                continue;
            }
            if direct && mt && self.panel.is_none() {
                self.wakeful.add(dev.as_raw_fd())?;
                self.panel = Some(Panel::new(path, dev, self.touch.clone())?);
                for w in &self.touch.writes {
                    fs::write(&w.path, &w.value).with_context(|| format!("write {} to {}", w.value, w.path))?;
                    skyward_sys::kmsg(&format!("wrote {} to {} for the touchscreen", w.value, w.path))?;
                }
            } else if keys {
                set_nonblocking(dev.as_raw_fd()).context("make buttons non-blocking")?;
                self.wakeful.add(dev.as_raw_fd())?;
                self.buttons.push((path, dev));
            }
        }
        Ok(())
    }

    /// Empty the watch's queue; true when /dev/input changed.
    fn changed(&self) -> Result<bool> {
        let mut buf = [0u8; 4096];
        let mut any = false;
        loop {
            let n = unsafe { libc::read(self.watch.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) };
            if n >= 0 {
                any = true;
                continue;
            }
            let err = io::Error::last_os_error();
            match err.kind() {
                ErrorKind::WouldBlock => return Ok(any),
                ErrorKind::Interrupted => continue,
                _ => return Err(err).context("read /dev/input changes"),
            }
        }
    }

    /// Whether a touch panel has come up.
    pub fn has_panel(&self) -> bool {
        self.panel.is_some()
    }

    /// Readable while a device has something queued, or /dev/input changed.
    pub fn fd(&self) -> RawFd {
        self.wakeful.fd()
    }

    /// Everything the devices have queued, as touches and key presses.
    pub fn read(&mut self) -> Result<Vec<Event>> {
        if self.changed()? {
            self.scan()?;
        }
        let mut out = Vec::new();
        if let Some(panel) = &mut self.panel {
            match panel.read(self.w, self.h, &mut out) {
                Ok(()) => {}
                Err(e) if gone(&e) => {
                    eprintln!("input {}: removed", panel.path.display());
                    // The fingers it followed lift with it.
                    let at = monotonic_ms();
                    out.extend(panel.slots.lift_all().into_iter().map(|touch| Event::Touch(touch, at)));
                    self.seen.remove(&panel.path);
                    self.panel = None;
                }
                Err(e) => return Err(e).context("read touch events"),
            }
        }
        let mut removed = Vec::new();
        for (i, (path, b)) in self.buttons.iter_mut().enumerate() {
            match b.fetch_events() {
                Ok(events) => {
                    // The kernel's own repeats of a key held are left out;
                    // the UI times its own.
                    for e in events {
                        if let EventSummary::Key(_, code, value @ (0 | 1)) = e.destructure()
                            && let Some(k) = key_of(code)
                        {
                            out.push(Event::Key(k, value == 1));
                        }
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {}
                Err(e) if gone(&e) => {
                    eprintln!("input {}: removed", path.display());
                    removed.push(i);
                }
                Err(e) => return Err(e).context("read button events"),
            }
        }
        for i in removed.into_iter().rev() {
            let (path, _) = self.buttons.remove(i);
            self.seen.remove(&path);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(got: (f32, f32), expected: (f32, f32)) {
        assert!(
            (got.0 - expected.0).abs() < 0.01 && (got.1 - expected.1).abs() < 0.01,
            "got {got:?}, expected {expected:?}"
        );
    }

    #[test]
    fn default_transform_preserves_direct_linear_mapping() {
        let touch = TouchConfig::default();
        approx_eq(map_point(0, 0, (0, 1199), (0, 2607), 1200.0, 2608.0, &touch), (0.0, 0.0));
        approx_eq(map_point(1199, 2607, (0, 1199), (0, 2607), 1200.0, 2608.0, &touch), (1200.0, 2608.0));
        approx_eq(map_point(600, 1304, (100, 1100), (200, 2408), 1200.0, 2608.0, &touch), (600.0, 1304.0));
    }

    #[test]
    fn sheng_portrait_digitizer_maps_to_landscape_panel_with_swap_xy_and_flip_y() {
        let touch = TouchConfig { swap_xy: true, flip_y: true, ..TouchConfig::default() };
        let x_range = (0, 20319);
        let y_range = (0, 30479);
        let (w, h) = (3048.0, 2032.0);

        approx_eq(map_point(20319, 0, x_range, y_range, w, h, &touch), (0.0, 0.0));
        approx_eq(map_point(20319, 30479, x_range, y_range, w, h, &touch), (w, 0.0));
        approx_eq(map_point(0, 0, x_range, y_range, w, h, &touch), (0.0, h));
        approx_eq(map_point(0, 30479, x_range, y_range, w, h, &touch), (w, h));
        approx_eq(map_point(5080, 7620, (0, 20320), (0, 30480), w, h, &touch), (762.0, 1524.0));
    }

    #[test]
    fn flip_x_and_swap_xy_combinations_apply_flips_after_swap() {
        let x_range = (0, 100);
        let y_range = (0, 200);
        let (w, h) = (400.0, 200.0);

        let fx = TouchConfig { flip_x: true, ..TouchConfig::default() };
        approx_eq(map_point(25, 50, x_range, y_range, w, h, &fx), (300.0, 50.0));

        let cw = TouchConfig { swap_xy: true, flip_x: true, ..TouchConfig::default() };
        approx_eq(map_point(25, 50, x_range, y_range, w, h, &cw), (300.0, 50.0));
        approx_eq(map_point(0, 200, x_range, y_range, w, h, &cw), (0.0, 0.0));

        let rot180 = TouchConfig { flip_x: true, flip_y: true, ..TouchConfig::default() };
        approx_eq(map_point(25, 50, x_range, y_range, w, h, &rot180), (300.0, 150.0));

        let deg = map_point(10, 10, (10, 10), (10, 10), w, h, &TouchConfig { swap_xy: true, flip_y: true, ..TouchConfig::default() });
        assert!(deg.0.is_finite() && deg.1.is_finite());
    }

    #[test]
    fn ignored_devices_filters_exact_stylus_names_only() {
        let touch = TouchConfig {
            ignored_devices: vec![
                "NVTCapacitivePen".to_string(),
                "NVTCapacitivePenM80p".to_string(),
                "NVTCapacitivePenP81c".to_string(),
            ],
            ..TouchConfig::default()
        };
        assert!(ignores_device(Some("NVTCapacitivePen"), &touch));
        assert!(ignores_device(Some("NVTCapacitivePenM80p"), &touch));
        assert!(ignores_device(Some("NVTCapacitivePenP81c"), &touch));
        assert!(!ignores_device(Some("NVTCapacitiveTouchScreen"), &touch));
        assert!(!ignores_device(Some("Xiaomi Touch"), &touch));
        assert!(!ignores_device(None, &touch));
        assert!(!ignores_device(Some("NVTCapacitivePen"), &TouchConfig::default()));
    }
}
