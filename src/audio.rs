use std::f32::consts::TAU;

const SR: f32 = 44_100.0;

fn sanitize_volume(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Sfx {
    Phaser = 0,
    DalekShot,
    Explosion,
    Hit,
    Hurt,
    Pickup,
    UiMove,
    UiSelect,
    UiBack,
    Klaxon,
    DalekVoice,
    Spawn,
    Heartbeat,
    Victory,
    Ricochet,
    Tribble,
    PolymorphAttack,
    SimulantAttack,
    GelfAttack,
    WaxDroidAttack,
    SkutterAttack,
    InquisitorAttack,
    Bazookoid,
}

pub const SFX_COUNT: usize = 23;

// ---------------------------------------------------------------------------
// Playback backend.
//
// macroquad/quad-snd's ALSA thread panics and stops forever when the PCM
// device reports an underrun, a suspend, or a device loss (see
// quad-snd-0.2.8/src/alsa_snd.rs). The Linux backend below owns its mixer
// thread instead: underruns are recovered, a lost device is reopened in the
// background, and no failure path is allowed to unwind out of the thread.
// Other platforms keep using macroquad's audio backend.
// ---------------------------------------------------------------------------

#[cfg(target_os = "linux")]
mod backend {
    use std::collections::HashMap;
    use std::ffi::{CStr, c_char, c_int, c_long, c_uint, c_ulong, c_void};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, Instant};

    const SAMPLE_RATE: u32 = 44_100;
    const CHANNELS: usize = 2;
    const FRAMES: usize = 4096;
    const STEREO_SAMPLES: usize = FRAMES * CHANNELS;
    const WAIT_MS: c_int = 20;
    const DEVICES: &[&[u8]] = &[b"default\0", b"pipewire\0", b"pulse\0"];

    const SND_PCM_STREAM_PLAYBACK: c_int = 0;
    const SND_PCM_ACCESS_RW_INTERLEAVED: c_int = 3;
    const SND_PCM_FORMAT_FLOAT_LE: c_int = 14;
    const EAGAIN: c_int = 11;
    const EINTR: c_int = 4;

    #[repr(C)]
    struct SndPcm {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct HwParams {
        _private: [u8; 0],
    }

    #[repr(C)]
    struct SwParams {
        _private: [u8; 0],
    }

    #[link(name = "asound")]
    unsafe extern "C" {
        fn snd_pcm_open(
            pcm: *mut *mut SndPcm,
            name: *const c_char,
            stream: c_int,
            mode: c_int,
        ) -> c_int;
        fn snd_pcm_close(pcm: *mut SndPcm) -> c_int;
        fn snd_pcm_prepare(pcm: *mut SndPcm) -> c_int;
        fn snd_pcm_wait(pcm: *mut SndPcm, timeout: c_int) -> c_int;
        fn snd_pcm_writei(pcm: *mut SndPcm, buffer: *const c_void, frames: c_ulong) -> c_long;
        fn snd_pcm_recover(pcm: *mut SndPcm, error: c_int, silent: c_int) -> c_int;
        fn snd_pcm_hw_params_malloc(params: *mut *mut HwParams) -> c_int;
        fn snd_pcm_hw_params_free(params: *mut HwParams);
        fn snd_pcm_hw_params_any(pcm: *mut SndPcm, params: *mut HwParams) -> c_int;
        fn snd_pcm_hw_params_set_access(
            pcm: *mut SndPcm,
            params: *mut HwParams,
            access: c_int,
        ) -> c_int;
        fn snd_pcm_hw_params_set_format(
            pcm: *mut SndPcm,
            params: *mut HwParams,
            format: c_int,
        ) -> c_int;
        fn snd_pcm_hw_params_set_channels(
            pcm: *mut SndPcm,
            params: *mut HwParams,
            channels: c_uint,
        ) -> c_int;
        fn snd_pcm_hw_params_set_rate_near(
            pcm: *mut SndPcm,
            params: *mut HwParams,
            rate: *mut c_uint,
            dir: *mut c_int,
        ) -> c_int;
        fn snd_pcm_hw_params_set_buffer_size_near(
            pcm: *mut SndPcm,
            params: *mut HwParams,
            size: *mut c_ulong,
        ) -> c_int;
        fn snd_pcm_hw_params(pcm: *mut SndPcm, params: *mut HwParams) -> c_int;
        fn snd_pcm_sw_params_malloc(params: *mut *mut SwParams) -> c_int;
        fn snd_pcm_sw_params_free(params: *mut SwParams);
        fn snd_pcm_sw_params_current(pcm: *mut SndPcm, params: *mut SwParams) -> c_int;
        fn snd_pcm_sw_params_set_start_threshold(
            pcm: *mut SndPcm,
            params: *mut SwParams,
            threshold: c_ulong,
        ) -> c_int;
        fn snd_pcm_sw_params(pcm: *mut SndPcm, params: *mut SwParams) -> c_int;
        fn snd_strerror(error: c_int) -> *const c_char;
    }

    struct HwParamsGuard(*mut HwParams);

    impl Drop for HwParamsGuard {
        fn drop(&mut self) {
            unsafe { snd_pcm_hw_params_free(self.0) };
        }
    }

    struct SwParamsGuard(*mut SwParams);

    impl Drop for SwParamsGuard {
        fn drop(&mut self) {
            unsafe { snd_pcm_sw_params_free(self.0) };
        }
    }

    fn alsa_error(code: c_int) -> String {
        let text = unsafe {
            let ptr = snd_strerror(code);
            if ptr.is_null() {
                String::new()
            } else {
                CStr::from_ptr(ptr).to_string_lossy().into_owned()
            }
        };
        if text.is_empty() {
            format!("ALSA error {code}")
        } else {
            format!("{text} (ALSA error {code})")
        }
    }

    fn check(code: c_int) -> Result<(), String> {
        if code < 0 {
            Err(alsa_error(code))
        } else {
            Ok(())
        }
    }

    fn sanitize_volume(v: f32) -> f32 {
        if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    #[derive(Clone, Copy, Debug)]
    pub struct Handle(u32);

    enum Command {
        Add(Handle, Vec<f32>),
        Play {
            sound: Handle,
            looped: bool,
            volume: f32,
        },
        SetVolume {
            sound: Handle,
            volume: f32,
        },
        Shutdown,
    }

    struct Voice {
        sound: Handle,
        pos: usize,
        looped: bool,
        volume: f32,
    }

    #[derive(Default)]
    struct Mixer {
        sounds: HashMap<u32, Vec<f32>>,
        voices: Vec<Voice>,
    }

    impl Mixer {
        fn apply(&mut self, command: Command) {
            match command {
                Command::Add(handle, samples) => {
                    if !samples.is_empty() {
                        self.sounds.insert(handle.0, samples);
                    }
                }
                Command::Play {
                    sound,
                    looped,
                    volume,
                } => {
                    let has_samples = self
                        .sounds
                        .get(&sound.0)
                        .is_some_and(|samples| !samples.is_empty());
                    if has_samples {
                        self.voices.push(Voice {
                            sound,
                            pos: 0,
                            looped,
                            volume: sanitize_volume(volume),
                        });
                    }
                }
                Command::SetVolume { sound, volume } => {
                    let volume = sanitize_volume(volume);
                    for voice in &mut self.voices {
                        if voice.sound.0 == sound.0 {
                            voice.volume = volume;
                        }
                    }
                }
                Command::Shutdown => {}
            }
        }

        /// Returns false when the engine should shut down.
        fn drain(&mut self, rx: &Receiver<Command>) -> bool {
            loop {
                match rx.try_recv() {
                    Ok(Command::Shutdown) => return false,
                    Ok(command) => self.apply(command),
                    Err(TryRecvError::Empty) => return true,
                    Err(TryRecvError::Disconnected) => return false,
                }
            }
        }

        fn fill(&mut self, buffer: &mut [f32]) {
            buffer.fill(0.0);
            let frames = buffer.len() / CHANNELS;
            let Mixer { sounds, voices } = self;
            let mut i = 0;
            while i < voices.len() {
                let (sound, start, looped, volume) = {
                    let voice = &voices[i];
                    (voice.sound, voice.pos, voice.looped, voice.volume)
                };
                let Some(data) = sounds.get(&sound.0) else {
                    voices.swap_remove(i);
                    continue;
                };
                if data.is_empty() {
                    voices.swap_remove(i);
                    continue;
                }
                let mut pos = start;
                let mut frame = 0;
                let mut finished = false;
                while frame < frames {
                    if pos >= data.len() {
                        if looped {
                            pos = 0;
                        } else {
                            finished = true;
                            break;
                        }
                    }
                    let n = (data.len() - pos).min(frames - frame);
                    for k in 0..n {
                        let sample = data[pos + k] * volume;
                        let out = (frame + k) * CHANNELS;
                        buffer[out] += sample;
                        buffer[out + 1] += sample;
                    }
                    pos += n;
                    frame += n;
                    if pos >= data.len() && looped {
                        pos = 0;
                    }
                }
                voices[i].pos = pos;
                if finished {
                    voices.swap_remove(i);
                } else {
                    i += 1;
                }
            }
        }
    }

    enum WaitResult {
        Ready,
        Timeout,
        Recovered,
        Dead(c_int),
    }

    struct Device {
        pcm: *mut SndPcm,
    }

    impl Device {
        fn open() -> Result<Self, String> {
            let mut last_error = String::from("no ALSA playback device configured");
            for name in DEVICES {
                match Self::open_device(name) {
                    Ok(device) => return Ok(device),
                    Err(error) => {
                        let device = String::from_utf8_lossy(&name[..name.len() - 1]);
                        last_error = format!("{device}: {error}");
                    }
                }
            }
            Err(last_error)
        }

        fn open_device(name: &[u8]) -> Result<Self, String> {
            let mut pcm = std::ptr::null_mut();
            let rc = unsafe {
                snd_pcm_open(
                    &mut pcm,
                    name.as_ptr() as *const c_char,
                    SND_PCM_STREAM_PLAYBACK,
                    0,
                )
            };
            if rc < 0 {
                return Err(alsa_error(rc));
            }
            if pcm.is_null() {
                return Err("ALSA returned a null playback handle".to_owned());
            }
            let device = Self { pcm };
            device.configure()?;
            Ok(device)
        }

        fn configure(&self) -> Result<(), String> {
            let mut hw_ptr = std::ptr::null_mut();
            let rc = unsafe { snd_pcm_hw_params_malloc(&mut hw_ptr) };
            if rc < 0 {
                return Err(alsa_error(rc));
            }
            if hw_ptr.is_null() {
                return Err("ALSA could not allocate hardware parameters".to_owned());
            }
            let hw = HwParamsGuard(hw_ptr);

            let mut sw_ptr = std::ptr::null_mut();
            let rc = unsafe { snd_pcm_sw_params_malloc(&mut sw_ptr) };
            if rc < 0 {
                return Err(alsa_error(rc));
            }
            if sw_ptr.is_null() {
                return Err("ALSA could not allocate software parameters".to_owned());
            }
            let sw = SwParamsGuard(sw_ptr);

            let mut buffer_size = FRAMES as c_ulong;
            let mut rate = SAMPLE_RATE;
            unsafe {
                check(snd_pcm_hw_params_any(self.pcm, hw.0))?;
                check(snd_pcm_hw_params_set_access(
                    self.pcm,
                    hw.0,
                    SND_PCM_ACCESS_RW_INTERLEAVED,
                ))?;
                check(snd_pcm_hw_params_set_format(
                    self.pcm,
                    hw.0,
                    SND_PCM_FORMAT_FLOAT_LE,
                ))?;
                check(snd_pcm_hw_params_set_channels(
                    self.pcm,
                    hw.0,
                    CHANNELS as c_uint,
                ))?;
                check(snd_pcm_hw_params_set_rate_near(
                    self.pcm,
                    hw.0,
                    &mut rate,
                    std::ptr::null_mut(),
                ))?;
                check(snd_pcm_hw_params_set_buffer_size_near(
                    self.pcm,
                    hw.0,
                    &mut buffer_size,
                ))?;
                check(snd_pcm_hw_params(self.pcm, hw.0))?;
                check(snd_pcm_sw_params_current(self.pcm, sw.0))?;
                check(snd_pcm_sw_params_set_start_threshold(self.pcm, sw.0, 0))?;
                check(snd_pcm_sw_params(self.pcm, sw.0))?;
                check(snd_pcm_prepare(self.pcm))?;
            }
            Ok(())
        }

        fn wait(&mut self) -> WaitResult {
            let rc = unsafe { snd_pcm_wait(self.pcm, WAIT_MS) };
            if rc > 0 {
                WaitResult::Ready
            } else if rc == 0 {
                WaitResult::Timeout
            } else if self.recover(rc) {
                WaitResult::Recovered
            } else {
                WaitResult::Dead(rc)
            }
        }

        fn recover(&mut self, error: c_int) -> bool {
            let rc = unsafe { snd_pcm_recover(self.pcm, error, 1) };
            if rc < 0 {
                eprintln!("audio: ALSA recovery failed: {}", alsa_error(rc));
                false
            } else {
                true
            }
        }

        fn write(&mut self, buffer: &[f32]) -> bool {
            let frames = buffer.len() / CHANNELS;
            let mut written = 0;
            let mut stalled = 0;
            while written < frames {
                let ptr = unsafe { buffer.as_ptr().add(written * CHANNELS) as *const c_void };
                let rc = unsafe { snd_pcm_writei(self.pcm, ptr, (frames - written) as c_ulong) };
                if rc > 0 {
                    written += rc as usize;
                    stalled = 0;
                    continue;
                }
                if rc == 0 {
                    stalled += 1;
                    if stalled >= 10 {
                        return false;
                    }
                    thread::sleep(Duration::from_millis(2));
                    continue;
                }
                let error = rc as c_int;
                if error == -EAGAIN || error == -EINTR {
                    thread::sleep(Duration::from_millis(1));
                    continue;
                }
                if self.recover(error) {
                    continue;
                }
                stalled += 1;
                if stalled >= 3 {
                    return false;
                }
                thread::sleep(Duration::from_millis(5));
            }
            true
        }
    }

    impl Drop for Device {
        fn drop(&mut self) {
            unsafe {
                snd_pcm_close(self.pcm);
            }
        }
    }

    fn audio_thread(rx: Receiver<Command>) {
        let mut mixer = Mixer::default();
        let mut device: Option<Device> = None;
        let mut next_open = Instant::now();
        let mut retry_delay = Duration::from_millis(500);
        let mut last_open_log: Option<Instant> = None;
        let mut buffer = vec![0.0f32; STEREO_SAMPLES];

        loop {
            if !mixer.drain(&rx) {
                break;
            }

            let mut reconnect = false;
            if let Some(dev) = device.as_mut() {
                match dev.wait() {
                    WaitResult::Ready => {
                        if !mixer.drain(&rx) {
                            break;
                        }
                        mixer.fill(&mut buffer);
                        if !dev.write(&buffer) {
                            eprintln!("audio: output device failed while writing; reconnecting");
                            reconnect = true;
                        }
                    }
                    WaitResult::Timeout => thread::sleep(Duration::from_millis(1)),
                    WaitResult::Recovered => {}
                    WaitResult::Dead(error) => {
                        eprintln!(
                            "audio: output device lost ({}); reconnecting",
                            alsa_error(error)
                        );
                        reconnect = true;
                    }
                }
            }

            if reconnect {
                device = None;
                retry_delay = Duration::from_millis(500);
                next_open = Instant::now() + Duration::from_millis(250);
            }

            if device.is_none() && Instant::now() >= next_open {
                match Device::open() {
                    Ok(dev) => {
                        eprintln!("audio: output device connected");
                        device = Some(dev);
                        retry_delay = Duration::from_millis(500);
                        last_open_log = None;
                    }
                    Err(error) => {
                        let now = Instant::now();
                        let should_log = match last_open_log {
                            None => true,
                            Some(last) => now.duration_since(last) >= Duration::from_secs(5),
                        };
                        if should_log {
                            eprintln!(
                                "audio: output device unavailable ({error}); retrying in background"
                            );
                            last_open_log = Some(now);
                        }
                        next_open = now + retry_delay;
                        retry_delay = (retry_delay * 2).min(Duration::from_secs(5));
                    }
                }
            }

            if device.is_none() {
                // Keep the song/SFX timeline moving while the device is away so
                // silent periods do not pile up finished voices in memory.
                mixer.fill(&mut buffer);
                thread::sleep(Duration::from_millis(80));
            }
        }
    }

    pub struct Engine {
        tx: Sender<Command>,
        thread: Option<JoinHandle<()>>,
        next_id: u32,
        dead: AtomicBool,
    }

    impl Engine {
        pub fn new() -> Self {
            let (tx, rx) = mpsc::channel();
            let thread = thread::Builder::new()
                .name("rd-audio".to_owned())
                .spawn(move || audio_thread(rx))
                .ok();
            Self {
                tx,
                thread,
                next_id: 0,
                dead: AtomicBool::new(false),
            }
        }

        fn send(&self, command: Command) -> bool {
            if self.tx.send(command).is_ok() {
                return true;
            }
            if !self.dead.swap(true, Ordering::Relaxed) {
                eprintln!("audio: mixer thread stopped; further sounds will be skipped");
            }
            false
        }

        pub async fn load(&mut self, samples: &[f32]) -> Option<Handle> {
            if samples.is_empty() {
                eprintln!("audio: ignored an empty sample buffer");
                return None;
            }
            let handle = Handle(self.next_id);
            self.next_id = self.next_id.wrapping_add(1);
            if self.send(Command::Add(handle, samples.to_vec())) {
                Some(handle)
            } else {
                None
            }
        }

        pub fn play(&self, handle: &Handle, looped: bool, volume: f32) {
            self.send(Command::Play {
                sound: *handle,
                looped,
                volume,
            });
        }

        pub fn set_volume(&self, handle: &Handle, volume: f32) {
            self.send(Command::SetVolume {
                sound: *handle,
                volume,
            });
        }
    }

    impl Drop for Engine {
        fn drop(&mut self) {
            let _ = self.tx.send(Command::Shutdown);
            if let Some(thread) = self.thread.take()
                && thread.join().is_err()
            {
                eprintln!("audio: mixer thread panicked during shutdown");
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn assert_buffer(actual: &[f32], expected: &[f32]) {
            assert_eq!(actual.len(), expected.len());
            for (i, (actual, expected)) in actual.iter().zip(expected).enumerate() {
                assert!(
                    (actual - expected).abs() < 1e-6,
                    "sample {i}: expected {expected}, got {actual}"
                );
            }
        }

        #[test]
        fn non_looped_voice_finishes_and_is_removed() {
            let mut mixer = Mixer::default();
            mixer.apply(Command::Add(Handle(1), vec![0.5, 0.5]));
            mixer.apply(Command::Play {
                sound: Handle(1),
                looped: false,
                volume: 1.0,
            });

            let mut out = vec![0.0; 8];
            mixer.fill(&mut out);
            assert_buffer(&out, &[0.5, 0.5, 0.5, 0.5, 0.0, 0.0, 0.0, 0.0]);
            assert!(mixer.voices.is_empty());

            mixer.fill(&mut out);
            assert_buffer(&out, &[0.0; 8]);
        }

        #[test]
        fn looped_voice_wraps_exactly_at_buffer_boundaries() {
            let mut mixer = Mixer::default();
            mixer.apply(Command::Add(Handle(1), vec![0.25, -0.25, 0.5]));
            mixer.apply(Command::Play {
                sound: Handle(1),
                looped: true,
                volume: 1.0,
            });

            let mut out = vec![0.0; 8];
            mixer.fill(&mut out);
            assert_buffer(&out, &[0.25, 0.25, -0.25, -0.25, 0.5, 0.5, 0.25, 0.25]);

            mixer.fill(&mut out);
            assert_buffer(&out, &[-0.25, -0.25, 0.5, 0.5, 0.25, 0.25, -0.25, -0.25]);
            assert_eq!(mixer.voices.len(), 1);
        }

        #[test]
        fn volume_changes_affect_playing_voices_and_non_finite_is_silent() {
            let mut mixer = Mixer::default();
            mixer.apply(Command::Add(Handle(1), vec![1.0]));
            mixer.apply(Command::Play {
                sound: Handle(1),
                looped: true,
                volume: 1.0,
            });

            mixer.apply(Command::SetVolume {
                sound: Handle(1),
                volume: 0.25,
            });
            let mut out = vec![0.0; 4];
            mixer.fill(&mut out);
            assert_buffer(&out, &[0.25; 4]);

            mixer.apply(Command::SetVolume {
                sound: Handle(1),
                volume: f32::NAN,
            });
            mixer.fill(&mut out);
            assert_buffer(&out, &[0.0; 4]);
            assert_eq!(mixer.voices[0].volume, 0.0);
        }

        #[test]
        fn overlapping_voices_are_summed() {
            let mut mixer = Mixer::default();
            mixer.apply(Command::Add(Handle(1), vec![0.1, 0.1]));
            mixer.apply(Command::Add(Handle(2), vec![0.2, -0.2]));
            for sound in [Handle(1), Handle(2)] {
                mixer.apply(Command::Play {
                    sound,
                    looped: false,
                    volume: 1.0,
                });
            }

            let mut out = vec![0.0; 8];
            mixer.fill(&mut out);
            assert!(out.iter().all(|sample| sample.is_finite()));
            assert!((out[0] - 0.3).abs() < 1e-6);
            assert!((out[1] - 0.3).abs() < 1e-6);
            assert!((out[2] + 0.1).abs() < 1e-6);
            assert!((out[3] + 0.1).abs() < 1e-6);
            assert!(mixer.voices.is_empty());
        }

        #[test]
        fn empty_and_odd_sized_buffers_are_safe() {
            let mut mixer = Mixer::default();
            mixer.apply(Command::Add(Handle(1), Vec::new()));
            mixer.apply(Command::Play {
                sound: Handle(1),
                looped: true,
                volume: 1.0,
            });
            assert!(mixer.voices.is_empty());

            let mut out = [7.0; 5];
            mixer.fill(&mut out);
            assert_buffer(&out, &[0.0; 5]);
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod backend {
    use macroquad::audio::{
        PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume,
    };

    #[derive(Clone)]
    pub struct Handle(Sound);

    pub struct Engine;

    impl Engine {
        pub fn new() -> Self {
            Self
        }

        pub async fn load(&mut self, samples: &[f32]) -> Option<Handle> {
            if samples.is_empty() {
                eprintln!("audio: ignored an empty sample buffer");
                return None;
            }
            let data = super::wav_bytes(samples);
            load_sound_from_bytes(&data).await.ok().map(Handle)
        }

        pub fn play(&self, handle: &Handle, looped: bool, volume: f32) {
            play_sound(&handle.0, PlaySoundParams { looped, volume });
        }

        pub fn set_volume(&self, handle: &Handle, volume: f32) {
            set_sound_volume(&handle.0, volume);
        }
    }
}

pub struct Audio {
    engine: backend::Engine,
    music: Option<backend::Handle>,
    ambient: Option<backend::Handle>,
    sfx: Vec<Option<backend::Handle>>,
    music_volume: f32,
    sfx_volume: f32,
}

impl Audio {
    pub async fn new() -> Self {
        let music_samples = make_music();
        let ambient_samples = make_ambient();
        // Keep this array in Sfx discriminant order and let the compiler check
        // that every slot is filled.
        let sfx_samples: [Vec<f32>; SFX_COUNT] = [
            make_phaser(),
            make_dalek_shot(),
            make_explosion(),
            make_hit(),
            make_hurt(),
            make_pickup(),
            make_ui_move(),
            make_ui_select(),
            make_ui_back(),
            make_klaxon(),
            make_dalek_voice(),
            make_spawn(),
            make_heartbeat(),
            make_victory(),
            make_ricochet(),
            make_tribble_coo(),
            make_polymorph_attack(),
            make_simulant_attack(),
            make_gelf_attack(),
            make_wax_droid_attack(),
            make_skutter_attack(),
            make_inquisitor_attack(),
            make_bazookoid(),
        ];

        // Generate everything before starting the mixer thread so synthesis
        // cannot stall the audio device during startup.
        let mut engine = backend::Engine::new();
        let mut sfx = Vec::with_capacity(SFX_COUNT);
        for samples in &sfx_samples {
            sfx.push(engine.load(samples).await);
        }
        let music = engine.load(&music_samples).await;
        let ambient = engine.load(&ambient_samples).await;
        debug_assert_eq!(sfx.len(), SFX_COUNT);
        Self {
            engine,
            music,
            ambient,
            sfx,
            music_volume: 0.6,
            sfx_volume: 0.8,
        }
    }

    pub fn start(&mut self, music_volume: f32) {
        self.set_music_volume(music_volume);
        if let Some(m) = &self.music {
            self.engine.play(m, true, self.music_volume * 0.48);
        }
        if let Some(a) = &self.ambient {
            self.engine.play(a, true, self.music_volume * 0.20);
        }
    }

    pub fn set_music_volume(&mut self, v: f32) {
        self.music_volume = sanitize_volume(v);
        if let Some(m) = &self.music {
            self.engine.set_volume(m, self.music_volume * 0.48);
        }
        if let Some(a) = &self.ambient {
            self.engine.set_volume(a, self.music_volume * 0.20);
        }
    }

    pub fn set_sfx_volume(&mut self, v: f32) {
        self.sfx_volume = sanitize_volume(v);
    }

    pub fn play(&self, sfx: Sfx) {
        self.play_scaled(sfx, 1.0);
    }

    pub fn play_scaled(&self, sfx: Sfx, scale: f32) {
        if self.sfx_volume <= 0.001 {
            return;
        }
        if let Some(Some(s)) = self.sfx.get(sfx as usize) {
            let volume = sanitize_volume(self.sfx_volume * scale);
            if volume > 0.0 {
                self.engine.play(s, false, volume);
            }
        }
    }
}

fn wav_bytes(samples: &[f32]) -> Vec<u8> {
    let data_len = samples.len().saturating_mul(2);
    let riff_len = (36usize.saturating_add(data_len)).min(u32::MAX as usize) as u32;
    let data_len = data_len.min(u32::MAX as usize) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_len.to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(SR as u32).to_le_bytes());
    out.extend_from_slice(&(SR as u32 * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let s = if s.is_finite() { *s } else { 0.0 };
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

fn saw(phase: f32) -> f32 {
    2.0 * (phase - phase.floor()) - 1.0
}

fn square(phase: f32, duty: f32) -> f32 {
    if phase - phase.floor() < duty {
        1.0
    } else {
        -1.0
    }
}

fn midi_freq(m: f32) -> f32 {
    440.0 * 2.0f32.powf((m - 69.0) / 12.0)
}

fn lp_coef(cutoff: f32) -> f32 {
    1.0 - (-TAU * cutoff / SR).exp()
}

fn add_at(buf: &mut [f32], idx: usize, v: f32) {
    let len = buf.len();
    if len > 0 {
        buf[idx % len] += v;
    }
}

fn wrap_idx(start: f32, offset: usize, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    let base = if start.is_finite() {
        (start * SR) as usize
    } else {
        0
    };
    base.wrapping_add(offset) % len
}

/// Peak-normalize a freshly synthesized buffer so every attack sound hits the
/// mixer at the same level.
fn normalize(buf: &mut [f32], target: f32) {
    let peak = buf
        .iter()
        .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
    if peak > 1e-6 {
        let gain = target / peak;
        for sample in buf.iter_mut() {
            *sample *= gain;
        }
    }
}

struct Noise(u32);

impl Noise {
    fn new(seed: u32) -> Self {
        Self(seed)
    }
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        ((self.0 >> 8) as f32 / 16_777_216.0) * 2.0 - 1.0
    }
}

// ---------------------------------------------------------------------------
// Music: an original 1970s hard-rock pastiche in E minor, 100 BPM, 8 bars.
// ---------------------------------------------------------------------------

fn make_music() -> Vec<f32> {
    let bpm = 100.0f32;
    let beat = 60.0 / bpm;
    let bars = 8;
    let len = ((bars as f32 * 4.0 * beat) * SR) as usize;
    let mut buf = vec![0.0f32; len];

    // E5 / E5 / C5 / D5 / E5 / E5 / C5 / D5
    let roots = [40.0, 40.0, 36.0, 38.0, 40.0, 40.0, 36.0, 38.0];

    for bar in 0..bars {
        let root = roots[bar];
        let bar_start = bar as f32 * 4.0 * beat;

        // driving palm-muted power chords
        let slots: &[f32] = if bar % 4 == 3 {
            &[0.0, 0.5, 1.0, 2.0, 2.5, 3.0, 3.5]
        } else {
            &[0.0, 0.5, 1.0, 2.0, 2.5, 3.0, 3.5]
        };
        for (i, &slot) in slots.iter().enumerate() {
            let start = bar_start + slot * beat;
            let dur = if slot == 3.5 { 0.36 } else { 0.22 };
            let muted = i != 0;
            add_power_chord(&mut buf, start, dur, root, 0.075, muted);
        }
        if bar % 4 == 3 {
            add_power_chord(&mut buf, bar_start + 2.0 * beat, 1.4, root, 0.065, false);
        }

        // bass
        for (slot, dur, transpose) in [
            (0.0f32, 0.42f32, 0.0f32),
            (1.0, 0.42, 0.0),
            (2.0, 0.42, 0.0),
            (3.0, 0.38, 0.0),
            (3.5, 0.32, 0.0),
        ] {
            add_bass(
                &mut buf,
                bar_start + slot * beat,
                dur * beat,
                root - 12.0 + transpose,
                0.20,
            );
        }

        // drums
        let kicks = if bar % 4 == 3 {
            &[0.0f32, 1.5, 2.0, 3.5][..]
        } else {
            &[0.0f32, 2.0, 2.5][..]
        };
        for &k in kicks {
            add_kick(&mut buf, bar_start + k * beat, 0.30);
        }
        for &s in &[1.0f32, 3.0] {
            add_snare(&mut buf, bar_start + s * beat, 0.22);
        }
        for h in 0..8 {
            let open = h == 7;
            add_hat(
                &mut buf,
                bar_start + h as f32 * 0.5 * beat,
                if open { 0.14 } else { 0.06 },
                if open { 0.10 } else { 0.055 },
            );
        }
        if bar == 0 || bar == 4 {
            add_crash(&mut buf, bar_start, 0.12);
        }

        // Hammond-ish organ stabs
        if bar % 2 == 1 {
            for slot in [1.5f32, 3.5] {
                add_organ_stab(&mut buf, bar_start + slot * beat, 0.16, root, 0.045);
            }
        }
    }

    // lead break over the last two bars
    let lead = [
        (24.0f32, 0.4f32, 64.0f32),
        (24.5, 0.4, 67.0),
        (25.0, 0.4, 69.0),
        (25.5, 0.9, 71.0),
        (27.0, 0.4, 74.0),
        (27.5, 0.4, 71.0),
        (28.0, 1.1, 69.0),
        (30.0, 0.4, 67.0),
        (30.5, 0.4, 69.0),
        (31.0, 0.8, 64.0),
    ];
    for (start_beat, dur_beats, note) in lead {
        add_lead(&mut buf, start_beat * beat, dur_beats * beat, note, 0.10);
    }

    // master
    let mut peak = 0.0f32;
    for s in buf.iter_mut() {
        *s = (*s * 1.3).tanh() * 0.95;
        peak = peak.max(s.abs());
    }
    if peak > 1e-6 {
        let g = 0.82 / peak;
        for s in buf.iter_mut() {
            *s *= g;
        }
    }
    // Remove the seam at the loop point with a tiny fade in/out.
    let fade = (0.010 * SR) as usize;
    let len = buf.len();
    for i in 0..fade.min(len / 2) {
        let t = i as f32 / fade as f32;
        buf[i] *= t;
        buf[len - 1 - i] *= t;
    }
    buf
}

fn add_power_chord(buf: &mut [f32], start: f32, dur: f32, root: f32, gain: f32, muted: bool) {
    for (ni, interval) in [0.0f32, 7.0, 12.0].iter().enumerate() {
        let _n_start = start + ni as f32 * 0.006;
        let f = midi_freq(root + *interval);
        let n = (dur * SR) as usize;
        let mut phase1 = 0.0f32;
        let mut phase2 = 0.0f32;
        let mut lp = 0.0f32;
        let coef = lp_coef(if muted { 1050.0 } else { 2400.0 });
        let mut noise = Noise::new((start * 1000.0) as u32 + ni as u32 * 17);
        for i in 0..n {
            let t = i as f32 / SR;
            let dt = 1.0 / SR;
            phase1 = (phase1 + f * dt) % 1.0;
            phase2 = (phase2 + f * 1.0035 * dt) % 1.0;
            let attack = (t / 0.004).min(1.0);
            let decay = 0.52 + 0.48 * (-t * 5.0).exp();
            let release = ((dur - t) / 0.035).clamp(0.0, 1.0);
            let click = noise.next() * (-t * 180.0).exp() * 0.35;
            let raw = saw(phase1) * 0.55 + saw(phase2) * 0.35 + square(phase1, 0.5) * 0.12 + click;
            let driven = (raw * 4.0).tanh();
            lp += (driven - lp) * coef;
            let v = lp * attack * decay * release * gain;
            add_at(buf, wrap_idx(start + ni as f32 * 0.006, i, buf.len()), v);
        }
    }
}

fn add_bass(buf: &mut [f32], start: f32, dur: f32, midi: f32, gain: f32) {
    let f = midi_freq(midi);
    let n = (dur * SR) as usize;
    let mut phase = 0.0f32;
    let mut lp = 0.0f32;
    let coef = lp_coef(280.0);
    for i in 0..n {
        let t = i as f32 / SR;
        phase = (phase + f / SR) % 1.0;
        let env = (t / 0.006).min(1.0) * (-t * 3.2).exp() * ((dur - t) / 0.03).clamp(0.0, 1.0);
        let raw = saw(phase) * 0.55 + (phase * TAU).sin() * 0.55;
        lp += (raw - lp) * coef;
        let v = (lp * 1.6).tanh() * env * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
    }
}

fn add_organ_stab(buf: &mut [f32], start: f32, dur: f32, root: f32, gain: f32) {
    for interval in [12.0f32, 15.0, 19.0] {
        let f = midi_freq(root + interval);
        let n = (dur * SR) as usize;
        let mut ph = 0.0f32;
        let mut ph2 = 0.0f32;
        for i in 0..n {
            let t = i as f32 / SR;
            ph = (ph + f / SR) % 1.0;
            ph2 = (ph2 + f * 1.01 / SR) % 1.0;
            let env = (t / 0.008).min(1.0) * (-t * 10.0).exp() * ((dur - t) / 0.05).clamp(0.0, 1.0);
            let v = ((ph * TAU).sin() * 0.6 + square(ph2, 0.35) * 0.18) * env * gain;
            add_at(buf, wrap_idx(start, i, buf.len()), v);
        }
    }
}

fn add_lead(buf: &mut [f32], start: f32, dur: f32, midi: f32, gain: f32) {
    let f = midi_freq(midi);
    let n = (dur * SR) as usize;
    let mut phase = 0.0f32;
    let mut lp = 0.0f32;
    let coef = lp_coef(3200.0);
    for i in 0..n {
        let t = i as f32 / SR;
        let vibrato = 1.0 + (TAU * 5.2 * t).sin() * 0.006;
        phase = (phase + f * vibrato / SR) % 1.0;
        let env = (t / 0.012).min(1.0) * (-t * 1.8).exp() * ((dur - t) / 0.09).clamp(0.0, 1.0);
        let raw = saw(phase) * 0.5 + square(phase, 0.42) * 0.2;
        lp += (raw - lp) * coef;
        let v = (lp * 2.6).tanh() * env * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
        // slapback
        add_at(buf, wrap_idx(start + 0.19, i, buf.len()), v * 0.30);
        add_at(buf, wrap_idx(start + 0.38, i, buf.len()), v * 0.11);
    }
}

fn add_kick(buf: &mut [f32], start: f32, gain: f32) {
    let n = (0.42 * SR) as usize;
    let mut phase = 0.0f32;
    let mut noise = Noise::new(0x1234);
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 42.0 + 90.0 * (-t * 40.0).exp();
        phase = (phase + f / SR) % 1.0;
        let click = noise.next() * (-t * 220.0).exp() * 0.25;
        let v = ((phase * TAU).sin() * (-t * 8.5).exp() + click) * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
    }
}

fn add_snare(buf: &mut [f32], start: f32, gain: f32) {
    let n = (0.30 * SR) as usize;
    let mut noise = Noise::new(0x77aa_3211);
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = noise.next();
        let hp = w - prev;
        prev = w;
        let body = (TAU * 185.0 * t).sin() * (-t * 24.0).exp() * 0.5;
        let v = (hp * 0.65 * (-t * 18.0).exp() + body) * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
    }
}

fn add_hat(buf: &mut [f32], start: f32, dur: f32, gain: f32) {
    let n = (dur * SR) as usize;
    let mut noise = Noise::new(0xabe1_2345);
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = noise.next();
        let hp = w - prev;
        prev = w;
        let v = hp * (-t * 55.0).exp() * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
    }
}

fn add_crash(buf: &mut [f32], start: f32, gain: f32) {
    let n = (1.8 * SR) as usize;
    let mut noise = Noise::new(0x0bad_f00d);
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = noise.next();
        let hp = w - prev * 0.7;
        prev = w;
        let metal = ((TAU * 4100.0 * t).sin() + (TAU * 6170.0 * t).sin()) * 0.08;
        let v = (hp * 0.35 + metal) * (-t * 2.1).exp() * gain;
        add_at(buf, wrap_idx(start, i, buf.len()), v);
    }
}

// ---------------------------------------------------------------------------
// Ambience: engine room drone.
// ---------------------------------------------------------------------------

fn make_ambient() -> Vec<f32> {
    let dur = 12.0f32;
    let len = (dur * SR) as usize;
    let mut buf = vec![0.0f32; len];
    let mut lp = 0.0f32;
    let mut noise = Noise::new(0xdead_beef);
    for i in 0..len {
        let t = i as f32 / SR;
        let lfo = 0.6 + 0.4 * (TAU * 0.07 * t).sin();
        let hum = (TAU * 38.0 * t).sin() * 0.055
            + (TAU * 57.0 * t).sin() * 0.035
            + (TAU * 114.0 * t).sin() * 0.012;
        lp += (noise.next() - lp) * lp_coef(180.0);
        let v = (hum + lp * 0.08) * lfo;
        buf[i] = v;
    }
    // occasional distant metallic creaks
    for (start, f) in [(2.4f32, 720.0f32), (6.8, 540.0), (10.1, 860.0)] {
        let n = (1.4 * SR) as usize;
        let mut ph = 0.0f32;
        for i in 0..n {
            let t = i as f32 / SR;
            ph = (ph + f * (1.0 - t * 0.08) / SR) % 1.0;
            let env = (t / 0.02).min(1.0) * (-t * 2.5).exp();
            add_at(
                &mut buf,
                wrap_idx(start, i, len),
                (ph * TAU).sin() * env * 0.018,
            );
        }
    }
    let peak = buf.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak > 1e-6 {
        let g = 0.30 / peak;
        for s in &mut buf {
            *s *= g;
        }
    }
    buf
}

// ---------------------------------------------------------------------------
// Sound effects
// ---------------------------------------------------------------------------

fn make_phaser() -> Vec<f32> {
    let dur = 0.34f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut noise = Noise::new(0x1234_aaaa);
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 170.0 + 2100.0 * (-t * 10.0).exp();
        phase = (phase + f / SR) % 1.0;
        let modu = (TAU * 33.0 * t).sin();
        let raw = (phase * TAU).sin() * (0.65 + 0.35 * modu) + square(phase, 0.35) * 0.14;
        let crack = noise.next() * (-t * 140.0).exp() * 0.4;
        let env = (t / 0.003).min(1.0) * (-t * 8.5).exp();
        out[i] = (raw * 1.7).tanh() * env * 0.55 + crack;
    }
    out
}

/// Heavy Bazookoid discharge: a deep displacement thump, a torn-noise
/// pressure wave and a ringing energy coil.
fn make_bazookoid() -> Vec<f32> {
    let dur = 0.55f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut low = 0.0f32;
    let mut coil = 0.0f32;
    let mut noise = Noise::new(0xb42a_0c1d);
    let mut lp = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 92.0 * (-t * 5.5).exp() + 34.0;
        low = (low + f / SR) % 1.0;
        coil = (coil + (780.0 - 260.0 * t) / SR) % 1.0;
        let thump = (low * TAU).sin() * (-t * 7.0).exp() * 0.70;
        let grit = noise.next();
        lp += (grit - lp) * lp_coef(1400.0);
        let blast = lp * (t / 0.004).min(1.0) * (-t * 12.0).exp() * 0.55;
        let ring = (coil * TAU).sin() * (-t * 9.0).exp() * 0.16;
        out[i] = (thump + blast + ring) * 1.25;
    }
    normalize(&mut out, 0.88);
    out
}

fn make_dalek_shot() -> Vec<f32> {
    let dur = 0.32f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 380.0 + 900.0 * (-t * 7.0).exp();
        phase = (phase + f / SR) % 1.0;
        let modu = (TAU * 58.0 * t).sin();
        let raw = saw(phase) * 0.55 + square(phase * 1.5, 0.3) * 0.2;
        let env = (t / 0.004).min(1.0) * (-t * 11.0).exp();
        out[i] = (raw * 2.6).tanh() * (0.6 + modu * 0.4) * env * 0.5;
    }
    out
}

fn make_explosion() -> Vec<f32> {
    let dur = 1.15f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5150_1234);
    let mut lp = 0.0f32;
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        lp += (noise.next() - lp) * lp_coef(240.0 + 900.0 * (-t * 4.0).exp());
        phase = (phase + (35.0 + 50.0 * (-t * 22.0).exp()) / SR) % 1.0;
        let env = (t / 0.006).min(1.0) * (-t * 4.2).exp();
        let crackle = noise.next() * (-t * 7.0).exp() * 0.18;
        out[i] = (lp * 1.4 + (phase * TAU).sin() * 0.5 + crackle) * env * 0.75;
    }
    out
}

fn make_hit() -> Vec<f32> {
    let dur = 0.12f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x9abc_1111);
    for i in 0..n {
        let t = i as f32 / SR;
        let env = (-t * 35.0).exp();
        out[i] = (noise.next() * 0.5 + (TAU * 260.0 * t).sin() * 0.4) * env * 0.45;
    }
    out
}

fn make_hurt() -> Vec<f32> {
    let dur = 0.4f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x42af_4444);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        phase = (phase + (70.0 + 40.0 * (-t * 10.0).exp()) / SR) % 1.0;
        let env = (-t * 9.0).exp();
        out[i] = ((phase * TAU).sin() * 0.6 + noise.next() * 0.25) * env * 0.55;
    }
    out
}

fn make_pickup() -> Vec<f32> {
    let dur = 0.65f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    for (k, f) in [523.25f32, 659.25, 783.99, 1046.5].iter().enumerate() {
        let start = k as f32 * 0.09;
        let nn = (0.4 * SR) as usize;
        let mut phase = 0.0f32;
        for i in 0..nn {
            let t = i as f32 / SR;
            phase = (phase + f / SR) % 1.0;
            let env = (t / 0.006).min(1.0) * (-t * 8.0).exp();
            let v = ((phase * TAU).sin() * 0.6 + (phase * TAU * 2.0).sin() * 0.2) * env * 0.13;
            add_at(&mut out, wrap_idx(start, i, n), v);
        }
    }
    out
}

fn make_ui_move() -> Vec<f32> {
    let n = (0.055 * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        phase = (phase + 880.0 / SR) % 1.0;
        out[i] = square(phase, 0.5) * (-t * 90.0).exp() * 0.12;
    }
    out
}

fn make_ui_select() -> Vec<f32> {
    let dur = 0.18f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    for (start, f) in [(0.0f32, 660.0f32), (0.075, 990.0)] {
        let nn = (0.12 * SR) as usize;
        let mut phase = 0.0f32;
        for i in 0..nn {
            let t = i as f32 / SR;
            phase = (phase + f / SR) % 1.0;
            let env = (t / 0.004).min(1.0) * (-t * 24.0).exp();
            add_at(
                &mut out,
                wrap_idx(start, i, n),
                square(phase, 0.35) * env * 0.12,
            );
        }
    }
    out
}

fn make_ui_back() -> Vec<f32> {
    let dur = 0.16f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    for (start, f) in [(0.0f32, 440.0f32), (0.07, 220.0)] {
        let nn = (0.10 * SR) as usize;
        let mut phase = 0.0f32;
        for i in 0..nn {
            let t = i as f32 / SR;
            phase = (phase + f / SR) % 1.0;
            let env = (t / 0.004).min(1.0) * (-t * 25.0).exp();
            add_at(
                &mut out,
                wrap_idx(start, i, n),
                square(phase, 0.5) * env * 0.10,
            );
        }
    }
    out
}

fn make_klaxon() -> Vec<f32> {
    let dur = 1.8f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let cycle = (t * 1.7).fract();
        let f = if cycle < 0.5 { 330.0 } else { 440.0 };
        phase = (phase + f / SR) % 1.0;
        let gate = ((t * 4.0).fract() < 0.82) as u8 as f32;
        let env = (t / 0.02).min(1.0) * ((dur - t) / 0.08).clamp(0.0, 1.0);
        out[i] = (square(phase, 0.5) * 0.16 + saw(phase) * 0.08) * gate * env * 0.7;
    }
    out
}

fn make_dalek_voice() -> Vec<f32> {
    let dur = 1.7f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut noise = Noise::new(0xd4_1e_c0);
    for i in 0..n {
        let t = i as f32 / SR;
        let syllable = match t {
            0.05..=0.32 => 1.0,
            0.38..=0.72 => 0.8,
            0.78..=1.10 => 0.9,
            1.16..=1.52 => 0.7,
            _ => 0.0,
        };
        let f = 94.0 + (TAU * 3.0 * t).sin() * 4.0;
        phase = (phase + f / SR) % 1.0;
        let ring = (TAU * 31.0 * t).sin();
        let raw = (saw(phase) * 0.6 + noise.next() * 0.18) * (0.55 + 0.45 * ring);
        let env = if syllable > 0.0 {
            (syllable * (1.0 - ((t * 9.0).fract()) * 0.7)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        out[i] = (raw * 3.5).tanh() * env * 0.28;
    }
    out
}

fn make_spawn() -> Vec<f32> {
    let dur = 0.85f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut noise = Noise::new(0x7777_1111);
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 80.0 + 1400.0 * (t / dur).powf(2.0);
        phase = (phase + f / SR) % 1.0;
        let shimmer = (TAU * 2900.0 * t).sin() * 0.1 + noise.next() * 0.08;
        let env = (t / 0.02).min(1.0) * ((dur - t) / 0.12).clamp(0.0, 1.0);
        out[i] = ((phase * TAU).sin() * 0.25 + shimmer) * env;
    }
    out
}

fn make_heartbeat() -> Vec<f32> {
    let dur = 0.85f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    for start in [0.0f32, 0.24] {
        let nn = (0.26 * SR) as usize;
        let mut phase = 0.0f32;
        for i in 0..nn {
            let t = i as f32 / SR;
            phase = (phase + (55.0 + 30.0 * (-t * 25.0).exp()) / SR) % 1.0;
            let env = (t / 0.006).min(1.0) * (-t * 15.0).exp();
            add_at(
                &mut out,
                wrap_idx(start, i, n),
                (phase * TAU).sin() * env * 0.45,
            );
        }
    }
    out
}

fn make_victory() -> Vec<f32> {
    let dur = 2.8f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    // big E major-ish rock chord and a snare hit
    for (k, interval) in [0.0f32, 7.0, 12.0, 16.0].iter().enumerate() {
        let f = midi_freq(40.0 + *interval);
        let nn = (2.5 * SR) as usize;
        let mut phase1 = 0.0f32;
        let mut phase2 = 0.0f32;
        let mut lp = 0.0f32;
        for i in 0..nn {
            let t = i as f32 / SR;
            phase1 = (phase1 + f / SR) % 1.0;
            phase2 = (phase2 + f * 1.004 / SR) % 1.0;
            let env = (t / 0.008).min(1.0) * (-t * 1.6).exp() * ((2.5 - t) / 0.2).clamp(0.0, 1.0);
            lp += (saw(phase1) + saw(phase2) * 0.7 - lp) * lp_coef(2000.0);
            add_at(
                &mut out,
                wrap_idx(k as f32 * 0.02, i, n),
                (lp * 2.0).tanh() * env * 0.16,
            );
        }
    }
    add_kick(&mut out, 0.0, 0.24);
    add_snare(&mut out, 0.0, 0.24);
    add_crash(&mut out, 0.0, 0.16);
    add_crash(&mut out, 1.4, 0.12);
    out
}

fn make_ricochet() -> Vec<f32> {
    let dur = 0.22f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5e1f_7701);
    let mut p1 = 0.0f32;
    let mut p2 = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        p1 = (p1 + (1850.0 - 900.0 * t) / SR) % 1.0;
        p2 = (p2 + (2900.0 - 1400.0 * t) / SR) % 1.0;
        let env = (t / 0.002).min(1.0) * (-t * 18.0).exp();
        let ring = (p1 * TAU).sin() * 0.35 + (p2 * TAU).sin() * 0.18;
        let click = noise.next() * (-t * 90.0).exp() * 0.35;
        out[i] = (ring + click) * env * 0.4;
    }
    out
}

fn make_tribble_coo() -> Vec<f32> {
    let dur = 0.6f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut overtone = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let f = 380.0 + 70.0 * (TAU * 5.5 * t).sin() + 18.0 * (TAU * 17.0 * t).sin();
        phase = (phase + f / SR) % 1.0;
        overtone = (overtone + f * 2.01 / SR) % 1.0;
        let env = (t / 0.03).min(1.0) * ((dur - t) / 0.18).clamp(0.0, 1.0);
        let purr = (phase * TAU).sin() * 0.55 + (overtone * TAU).sin() * 0.18;
        let tremolo = 0.72 + 0.28 * (TAU * 24.0 * t + 0.7).sin();
        out[i] = purr * tremolo * env * 0.16;
    }
    out
}

/// A wet, warbling morph squeal: two detuned oscillators sliding upward,
/// a wobbling lowpass full of slime noise, and a fast tremolo.
fn make_polymorph_attack() -> Vec<f32> {
    let dur = 0.80f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut phase = 0.0f32;
    let mut phase2 = 0.0f32;
    let mut wet = 0.0f32;
    let mut noise = Noise::new(0x7a17_9e42);
    for i in 0..n {
        let t = i as f32 / SR;
        let progress = t / dur;
        let warble = (TAU * 6.1 * t).sin() * 0.55 + (TAU * 17.7 * t + 0.9).sin() * 0.25;
        let f = 360.0 + 540.0 * progress + 150.0 * warble;
        phase = (phase + f / SR) % 1.0;
        phase2 = (phase2 + f * 1.47 / SR) % 1.0;
        let squeal =
            (phase * TAU).sin() * 0.55 + saw(phase2) * 0.25 + square(phase * 2.0, 0.32) * 0.10;
        let slime = noise.next();
        let cutoff = 700.0 + 1300.0 * (TAU * 3.7 * t + 0.4).sin().abs();
        wet += (squeal + slime * 0.35 - wet) * lp_coef(cutoff);
        let goo = (TAU * 29.0 * t + (TAU * 7.0 * t).sin()).sin();
        let env = (t / 0.015).min(1.0) * ((dur - t) / 0.15).clamp(0.0, 1.0);
        out[i] = ((wet * 1.8).tanh() * (0.75 + 0.25 * goo) + slime * 0.05) * env;
    }
    normalize(&mut out, 0.85);
    out
}

/// Heavy shotgun boom followed by armor plates rattling down.
fn make_simulant_attack() -> Vec<f32> {
    let dur = 0.75f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x51b0_0a7f);
    let mut boom_phase = 0.0f32;
    let mut lp = 0.0f32;
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = noise.next();
        let hp = w - prev;
        prev = w;
        lp += (w - lp) * lp_coef(160.0 + 600.0 * (-t * 10.0).exp());
        let f = 33.0 + 78.0 * (-t * 7.0).exp();
        boom_phase = (boom_phase + f / SR) % 1.0;
        let thump = (boom_phase * TAU).sin() * (-t * 6.5).exp();
        let blast = hp * (-t * 22.0).exp() * 0.5 + lp * (-t * 3.0).exp() * 1.2;
        let env = (t / 0.002).min(1.0);
        out[i] = ((blast + thump * 0.8) * 1.4).tanh() * env * 0.8;
    }

    // Armor rattle: short inharmonic clanks with a noise tick.
    let clanks = [
        (0.18f32, 0.50f32),
        (0.245, 0.42),
        (0.31, 0.34),
        (0.395, 0.27),
        (0.47, 0.20),
        (0.56, 0.14),
    ];
    for (k, &(start, gain)) in clanks.iter().enumerate() {
        let nn = (0.11 * SR) as usize;
        let mut ph1 = 0.0f32;
        let mut ph2 = 0.0f32;
        let mut tick = Noise::new(0x9001_0000 + k as u32 * 97);
        for j in 0..nn {
            let t = j as f32 / SR;
            ph1 = (ph1 + (2150.0 + k as f32 * 180.0) / SR) % 1.0;
            ph2 = (ph2 + (3370.0 - k as f32 * 110.0) / SR) % 1.0;
            let ring = (ph1 * TAU).sin() * 0.5 + (ph2 * TAU).sin() * 0.3;
            let dust = tick.next() * (-t * 300.0).exp() * 0.25;
            let env = (t / 0.001).min(1.0) * (-t * 55.0).exp();
            add_at(&mut out, wrap_idx(start, j, n), (ring + dust) * env * gain);
        }
    }
    normalize(&mut out, 0.88);
    out
}

/// An acidic spit: a sputtering high hiss, a short guttural croak, and a few
/// acid bubbles popping as the spray settles.
fn make_gelf_attack() -> Vec<f32> {
    let dur = 0.55f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x6e1f_0ac1);
    let mut prev = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = noise.next();
        let hp = w - prev;
        prev = w;
        let spit_env = (t / 0.003).min(1.0) * (-t * 9.0).exp();
        let sputter = square(t * 38.0, 0.60) * 0.5 + 0.5;
        let hiss = hp * (0.7 + 0.3 * (TAU * 11.0 * t).sin());
        let fizz = (TAU * (1800.0 + 600.0 * (TAU * 6.0 * t).sin()) * t).sin() * 0.04;
        out[i] = (hiss + fizz) * sputter * spit_env * 0.35;
    }

    // Guttural croak.
    let start = 0.20f32;
    let nn = (0.30 * SR) as usize;
    let mut phase = 0.0f32;
    let mut lp = 0.0f32;
    let mut croak_noise = Noise::new(0x0c0a_6b1e);
    for j in 0..nn {
        let t = j as f32 / SR;
        let f = 122.0 - 48.0 * (t / 0.30) + 9.0 * (TAU * 31.0 * t).sin();
        phase = (phase + f / SR) % 1.0;
        let raw = saw(phase) * 0.65 + square(phase * 0.5, 0.5) * 0.20 + croak_noise.next() * 0.15;
        lp += (raw - lp) * lp_coef(520.0);
        let pulse = square(t * 43.0, 0.58);
        let env = (t / 0.012).min(1.0) * ((0.30 - t) / 0.08).clamp(0.0, 1.0);
        add_at(
            &mut out,
            wrap_idx(start, j, n),
            (lp * 1.7).tanh() * pulse * env * 0.5,
        );
    }

    // Acid bubbles.
    for &(start, f0) in &[(0.34f32, 620.0f32), (0.41, 480.0), (0.47, 350.0)] {
        let nn = (0.06 * SR) as usize;
        let mut phase = 0.0f32;
        for j in 0..nn {
            let t = j as f32 / SR;
            phase = (phase + (f0 * (1.0 + 0.35 * t) - 220.0 * t) / SR) % 1.0;
            let env = (t / 0.003).min(1.0) * (-t * 40.0).exp();
            add_at(
                &mut out,
                wrap_idx(start, j, n),
                (phase * TAU).sin() * env * 0.12,
            );
        }
    }
    normalize(&mut out, 0.85);
    out
}

/// A blade whoosh followed by a low, melting wax hum.
fn make_wax_droid_attack() -> Vec<f32> {
    let dur = 0.60f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x170a_2e11);
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    let mut hum_phase = 0.0f32;
    let mut hum2_phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        // Blade whoosh: a noise band that opens up and closes again.
        let sweep = (t / 0.34).clamp(0.0, 1.0);
        let whoosh_env = if t < 0.34 {
            let p = t / 0.34;
            (p * std::f32::consts::PI).sin().powi(2)
        } else {
            0.0
        };
        let w = noise.next();
        let cutoff = 320.0 + 2900.0 * sweep;
        lp += (w - lp) * lp_coef(cutoff);
        lp2 += (lp - lp2) * lp_coef((cutoff * 0.25).max(80.0));
        let band = lp - lp2;
        // Shimmer at the blade's edge.
        let shimmer = (TAU * 2850.0 * t).sin() * 0.10 * (t / 0.16).min(1.0) * (-t * 5.0).exp();
        // Low wax-melt hum sinking in pitch.
        let hum_env = (t / 0.10).min(1.0) * ((dur - t) / 0.18).clamp(0.0, 1.0);
        let hum_f = 82.0 - 36.0 * (t / dur) + 3.0 * (TAU * 3.2 * t).sin();
        hum_phase = (hum_phase + hum_f / SR) % 1.0;
        hum2_phase = (hum2_phase + hum_f * 2.01 / SR) % 1.0;
        let hum = ((hum_phase * TAU).sin() * 0.5
            + saw(hum_phase) * 0.10
            + (hum2_phase * TAU).sin() * 0.08)
            * hum_env;
        out[i] = band * whoosh_env * 0.9 + shimmer + hum * 0.55;
    }
    normalize(&mut out, 0.85);
    out
}

/// An electric zap with a spray of tools clattering onto the deck.
fn make_skutter_attack() -> Vec<f32> {
    let dur = 0.45f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x5c07_7e12);
    let mut zap_phase = 0.0f32;
    let mut lp = 0.0f32;
    for i in 0..n {
        let t = i as f32 / SR;
        let w = noise.next();
        let env = if t < 0.16 {
            (t / 0.002).min(1.0) * (-t * 8.0).exp()
        } else {
            0.0
        };
        let f = 2500.0 + 900.0 * (TAU * 47.0 * t).sin() + 500.0 * (TAU * 13.0 * t).sin();
        zap_phase = (zap_phase + f / SR) % 1.0;
        let gate = square(t * 62.0, 0.55) * 0.5 + 0.5;
        let buzz = square(zap_phase, 0.5) * 0.45 + saw(zap_phase * 1.5) * 0.25 + w * 0.3;
        // A little low-end fizz under the zap.
        lp += (w - lp) * lp_coef(900.0);
        out[i] = ((buzz * 1.6).tanh() * 0.55 + lp * 0.25) * gate * env;
    }

    // Tool clatter: four short metallic knocks.
    let knocks = [
        (0.17f32, 0.35f32),
        (0.225, 0.30),
        (0.285, 0.25),
        (0.35, 0.20),
    ];
    for (k, &(start, gain)) in knocks.iter().enumerate() {
        let nn = (0.10 * SR) as usize;
        let mut ph1 = 0.0f32;
        let mut ph2 = 0.0f32;
        let mut ph3 = 0.0f32;
        let mut tick = Noise::new(0x7000_0000 + k as u32 * 131);
        for j in 0..nn {
            let t = j as f32 / SR;
            ph1 = (ph1 + (1850.0 + k as f32 * 310.0) / SR) % 1.0;
            ph2 = (ph2 + (2790.0 - k as f32 * 160.0) / SR) % 1.0;
            ph3 = (ph3 + (4090.0 + k as f32 * 230.0) / SR) % 1.0;
            let ring =
                (ph1 * TAU).sin() * 0.45 + (ph2 * TAU).sin() * 0.3 + (ph3 * TAU).sin() * 0.15;
            let tick_noise = tick.next() * (-t * 250.0).exp() * 0.3;
            let env = (t / 0.001).min(1.0) * (-t * 45.0).exp();
            add_at(
                &mut out,
                wrap_idx(start, j, n),
                (ring + tick_noise) * env * gain,
            );
        }
    }
    normalize(&mut out, 0.85);
    out
}

/// A deep gavel strike under a dark choir chord, then a metallic judgment boom.
fn make_inquisitor_attack() -> Vec<f32> {
    let dur = 0.90f32;
    let n = (dur * SR) as usize;
    let mut out = vec![0.0f32; n];
    let mut noise = Noise::new(0x1a09_9001);

    // Gavel strike.
    let gavel_n = (0.18 * SR) as usize;
    let mut phase = 0.0f32;
    for i in 0..gavel_n {
        let t = i as f32 / SR;
        phase = (phase + (38.0 + 90.0 * (-t * 24.0).exp()) / SR) % 1.0;
        let crack = noise.next() * (-t * 75.0).exp() * 0.35;
        let thump = (phase * TAU).sin() * (-t * 16.0).exp();
        add_at(&mut out, i, (thump * 0.7 + crack) * 0.8);
    }

    // Dark choir chord: detuned saw voices through a warm lowpass.
    for (k, interval) in [0.0f32, 7.0, 12.0, 15.0].iter().enumerate() {
        let f = midi_freq(45.0 + *interval);
        let nn = (0.82 * SR) as usize;
        let mut ph1 = 0.0f32;
        let mut ph2 = 0.0f32;
        let mut lp = 0.0f32;
        for j in 0..nn {
            let t = j as f32 / SR;
            let vib = 1.0 + (TAU * 4.7 * t + k as f32 * 0.7).sin() * 0.004;
            ph1 = (ph1 + f * vib / SR) % 1.0;
            ph2 = (ph2 + f * 1.007 * vib / SR) % 1.0;
            let env = (t / 0.06).min(1.0) * (-t * 1.7).exp() * ((0.82 - t) / 0.25).clamp(0.0, 1.0);
            let raw = saw(ph1) * 0.5 + saw(ph2) * 0.35 + (ph1 * TAU).sin() * 0.25;
            lp += (raw - lp) * lp_coef(620.0 + k as f32 * 90.0);
            add_at(&mut out, wrap_idx(0.02, j, n), lp * env * 0.09);
        }
    }

    // Metallic judgment boom: a low strike with inharmonic plate ring.
    let boom_start = 0.10f32;
    let bn = (0.78 * SR) as usize;
    let mut boom_phase = 0.0f32;
    let mut prev = 0.0f32;
    for j in 0..bn {
        let t = j as f32 / SR;
        let w = noise.next();
        let hp = w - prev;
        prev = w;
        boom_phase = (boom_phase + (34.0 + 60.0 * (-t * 12.0).exp()) / SR) % 1.0;
        let boom = (boom_phase * TAU).sin() * (-t * 5.5).exp() * 0.8;
        let plate = ((TAU * 383.0 * t).sin() * 0.45
            + (TAU * 571.0 * t).sin() * 0.28
            + (TAU * 884.0 * t).sin() * 0.16)
            * (t / 0.004).min(1.0)
            * (-t * 4.0).exp();
        let ring_noise = hp * (-t * 25.0).exp() * 0.18;
        add_at(
            &mut out,
            wrap_idx(boom_start, j, n),
            (boom + plate + ring_noise) * 0.5,
        );
    }
    normalize(&mut out, 0.88);
    out
}

/// Generate every soundtrack/SFX buffer and write them to WAV files.
/// This is a development helper for auditioning the procedural audio.
pub fn dump_audio(dir: &str) -> std::io::Result<()> {
    use std::fs;
    fs::create_dir_all(dir)?;
    let items: [(&str, Vec<f32>); 25] = [
        ("music_70s_rock", make_music()),
        ("ambient_engine", make_ambient()),
        ("phaser", make_phaser()),
        ("dalek_shot", make_dalek_shot()),
        ("explosion", make_explosion()),
        ("hit", make_hit()),
        ("hurt", make_hurt()),
        ("pickup", make_pickup()),
        ("ui_move", make_ui_move()),
        ("ui_select", make_ui_select()),
        ("ui_back", make_ui_back()),
        ("klaxon", make_klaxon()),
        ("dalek_voice", make_dalek_voice()),
        ("spawn", make_spawn()),
        ("heartbeat", make_heartbeat()),
        ("victory", make_victory()),
        ("ricochet", make_ricochet()),
        ("tribble", make_tribble_coo()),
        ("polymorph_attack", make_polymorph_attack()),
        ("simulant_attack", make_simulant_attack()),
        ("gelf_attack", make_gelf_attack()),
        ("wax_droid_attack", make_wax_droid_attack()),
        ("skutter_attack", make_skutter_attack()),
        ("inquisitor_attack", make_inquisitor_attack()),
        ("bazookoid", make_bazookoid()),
    ];
    for (name, samples) in items {
        fs::write(format!("{dir}/{name}.wav"), wav_bytes(&samples))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_procedural(name: &str, samples: &[f32], seconds: f32) {
        assert!(!samples.is_empty(), "{name} is empty");
        assert_eq!(
            samples.len(),
            (seconds * SR) as usize,
            "{name} has the wrong length"
        );
        let mut peak = 0.0f32;
        for (i, sample) in samples.iter().enumerate() {
            assert!(sample.is_finite(), "{name} has a non-finite sample at {i}");
            let magnitude = sample.abs();
            assert!(magnitude <= 4.0, "{name} sample {i} is too hot: {sample}");
            peak = peak.max(magnitude);
        }
        assert!(peak > 1e-4, "{name} is silent");
    }

    #[test]
    fn sfx_enum_matches_discriminants() {
        assert_eq!(Sfx::Phaser as usize, 0);
        assert_eq!(Sfx::Tribble as usize, 15);
        assert_eq!(Sfx::PolymorphAttack as usize, 16);
        assert_eq!(Sfx::SimulantAttack as usize, 17);
        assert_eq!(Sfx::GelfAttack as usize, 18);
        assert_eq!(Sfx::WaxDroidAttack as usize, 19);
        assert_eq!(Sfx::SkutterAttack as usize, 20);
        assert_eq!(Sfx::InquisitorAttack as usize, 21);
        assert_eq!(Sfx::Bazookoid as usize, SFX_COUNT - 1);
        assert_eq!(SFX_COUNT, 23);
    }

    #[test]
    fn wav_header_and_payload_are_valid() {
        let samples = [
            0.0,
            0.5,
            -0.5,
            1.0,
            -1.0,
            2.0,
            -2.0,
            f32::NAN,
            f32::INFINITY,
        ];
        let bytes = wav_bytes(&samples);
        assert_eq!(&bytes[0..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
        assert_eq!(&bytes[12..16], b"fmt ");
        assert_eq!(&bytes[36..40], b"data");
        assert_eq!(
            u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize,
            36 + samples.len() * 2
        );
        assert_eq!(u32::from_le_bytes(bytes[16..20].try_into().unwrap()), 16);
        assert_eq!(u16::from_le_bytes(bytes[20..22].try_into().unwrap()), 1);
        assert_eq!(u16::from_le_bytes(bytes[22..24].try_into().unwrap()), 1);
        assert_eq!(
            u32::from_le_bytes(bytes[24..28].try_into().unwrap()),
            SR as u32
        );
        assert_eq!(
            u32::from_le_bytes(bytes[28..32].try_into().unwrap()),
            SR as u32 * 2
        );
        assert_eq!(u16::from_le_bytes(bytes[32..34].try_into().unwrap()), 2);
        assert_eq!(u16::from_le_bytes(bytes[34..36].try_into().unwrap()), 16);
        assert_eq!(
            u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize,
            samples.len() * 2
        );
        assert_eq!(bytes.len(), 44 + samples.len() * 2);

        let decoded: Vec<i16> = bytes[44..]
            .chunks(2)
            .map(|chunk| i16::from_le_bytes([chunk[0], chunk[1]]))
            .collect();
        assert_eq!(
            decoded,
            vec![0, 16383, -16383, 32767, -32767, 32767, -32767, 0, 0]
        );

        let empty = wav_bytes(&[]);
        assert_eq!(empty.len(), 44);
        assert_eq!(u32::from_le_bytes(empty[4..8].try_into().unwrap()), 36);
        assert_eq!(u32::from_le_bytes(empty[40..44].try_into().unwrap()), 0);
    }

    #[test]
    fn sample_math_handles_empty_and_wrapped_buffers() {
        let mut empty: [f32; 0] = [];
        add_at(&mut empty, 7, 1.0);
        assert_eq!(wrap_idx(1.0, 7, 0), 0);

        let mut buffer = [0.0f32; 4];
        add_at(&mut buffer, 6, 0.5);
        assert_eq!(buffer[2], 0.5);
    }

    #[test]
    fn all_sfx_buffers_are_finite_and_reasonably_sized() {
        assert_procedural("phaser", &make_phaser(), 0.34);
        assert_procedural("dalek shot", &make_dalek_shot(), 0.32);
        assert_procedural("explosion", &make_explosion(), 1.15);
        assert_procedural("hit", &make_hit(), 0.12);
        assert_procedural("hurt", &make_hurt(), 0.40);
        assert_procedural("pickup", &make_pickup(), 0.65);
        assert_procedural("ui move", &make_ui_move(), 0.055);
        assert_procedural("ui select", &make_ui_select(), 0.18);
        assert_procedural("ui back", &make_ui_back(), 0.16);
        assert_procedural("klaxon", &make_klaxon(), 1.80);
        assert_procedural("dalek voice", &make_dalek_voice(), 1.70);
        assert_procedural("spawn", &make_spawn(), 0.85);
        assert_procedural("heartbeat", &make_heartbeat(), 0.85);
        assert_procedural("victory", &make_victory(), 2.80);
        assert_procedural("ricochet", &make_ricochet(), 0.22);
        assert_procedural("tribble", &make_tribble_coo(), 0.60);
    }

    #[test]
    fn channel01_attack_sfx_buffers_are_finite_and_normalized() {
        let attacks = [
            (
                "polymorph attack",
                make_polymorph_attack(),
                0.80f32,
                0.85f32,
            ),
            ("simulant attack", make_simulant_attack(), 0.75, 0.88),
            ("gelf attack", make_gelf_attack(), 0.55, 0.85),
            ("wax droid attack", make_wax_droid_attack(), 0.60, 0.85),
            ("skutter attack", make_skutter_attack(), 0.45, 0.85),
            ("inquisitor attack", make_inquisitor_attack(), 0.90, 0.88),
        ];
        for (name, samples, seconds, target_peak) in &attacks {
            assert_procedural(name, samples, *seconds);
            let peak = samples
                .iter()
                .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
            assert!(
                (peak - target_peak).abs() < 1e-3,
                "{name} peak {peak} is not normalized to {target_peak}"
            );
        }
    }

    #[test]
    fn channel01_attack_sfx_are_distinct() {
        let attacks = [
            ("polymorph", make_polymorph_attack()),
            ("simulant", make_simulant_attack()),
            ("gelf", make_gelf_attack()),
            ("wax droid", make_wax_droid_attack()),
            ("skutter", make_skutter_attack()),
            ("inquisitor", make_inquisitor_attack()),
        ];
        for (i, (name_a, a)) in attacks.iter().enumerate() {
            for (name_b, b) in attacks.iter().skip(i + 1) {
                let n = a.len().min(b.len());
                let dot: f32 = a[..n].iter().zip(&b[..n]).map(|(x, y)| x * y).sum();
                let norm_a: f32 = a[..n].iter().map(|x| x * x).sum::<f32>().sqrt();
                let norm_b: f32 = b[..n].iter().map(|x| x * x).sum::<f32>().sqrt();
                let correlation = (dot / (norm_a * norm_b)).abs();
                assert!(
                    correlation < 0.8,
                    "{name_a} and {name_b} sound too similar (correlation {correlation})"
                );
            }
        }
    }

    #[test]
    fn music_and_ambient_loop_buffers_are_valid() {
        let music = make_music();
        assert_procedural("music", &music, 19.2);
        assert!(music[0].abs() < 1e-3, "music loop start is not faded");
        assert!(
            music[music.len() - 1].abs() < 1e-6,
            "music loop end is not faded"
        );

        let ambient = make_ambient();
        assert_procedural("ambient", &ambient, 12.0);
    }
}
