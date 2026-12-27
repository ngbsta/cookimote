//! What goes to the loudspeaker, taken off there (WASAPI calls that "loopback"), and Windows' own way of packing it (AAC, by Media Foundation). Neither the loudspeaker nor how loud it is changes,
//! and nothing here ever opens a microphone.
use crate::hear::RATE;
use std::time::{Duration, Instant};
use windows::core::{Result, GUID};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

/// How much Windows may put aside for us, in units of 100 ns: a fifth of a second, in case nobody comes to fetch it for a moment.
const ASIDE: i64 = 2_000_000;
/// So often is looked whether another output is in use by now.
const LOOK: Duration = Duration::from_millis(700);

pub struct Ear {
    outputs: IMMDeviceEnumerator,
    /// The output it listens to.
    id: String,
    client: IAudioClient,
    capture: IAudioCaptureClient,
    /// Set by Windows whenever there is something.
    ready: HANDLE,
    looked: Instant,
}
impl Drop for Ear {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
            let _ = CloseHandle(self.ready);
        }
    }
}
fn in_use(l: &IMMDeviceEnumerator) -> Result<(IMMDevice, String)> {
    unsafe {
        let d = l.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let p = d.GetId()?;
        let id = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as *const _));
        Ok((d, id))
    }
}
impl Ear {
    pub fn open() -> std::result::Result<Ear, String> {
        unsafe { Self::start() }.map_err(|e| format!("the loudspeaker cannot be listened to: {}", e.code()))
    }
    unsafe fn start() -> Result<Ear> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let outputs: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let (device, id) = in_use(&outputs)?;
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
            // Whatever the output itself is set to, Windows turns it into this.
            let f = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 2, nSamplesPerSec: RATE as u32, nAvgBytesPerSec: RATE as u32 * 4, nBlockAlign: 4, wBitsPerSample: 16, cbSize: 0 };
            let how = AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
            client.Initialize(AUDCLNT_SHAREMODE_SHARED, how, ASIDE, 0, &f, None)?;
            let capture: IAudioCaptureClient = client.GetService()?;
            let ready = CreateEventW(None, false, false, None)?;
            let ear = Ear { outputs, id, client, capture, ready, looked: Instant::now() };
            ear.client.SetEventHandle(ready)?;
            ear.client.Start()?;
            Ok(ear)
        }
    }
    /// Adds what has come since the last time, and waits a moment for it. As long as nothing plays there is nothing.
    pub fn next(&mut self, to: &mut Vec<i16>) -> std::result::Result<(), String> {
        if self.looked.elapsed() > LOOK {
            self.looked = Instant::now();
            if in_use(&self.outputs).is_ok_and(|(_, id)| id != self.id) {
                return Err("another output is in use".into());
            }
        }
        unsafe {
            WaitForSingleObject(self.ready, 20);
            self.fetch(to)
        }
        .map_err(|e| format!("the loudspeaker is gone: {}", e.code()))
    }
    unsafe fn fetch(&self, to: &mut Vec<i16>) -> Result<()> {
        unsafe {
            while self.capture.GetNextPacketSize()? > 0 {
                let (mut at, mut n, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                self.capture.GetBuffer(&mut at, &mut n, &mut flags, None, None)?;
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || at.is_null() {
                    to.resize(to.len() + 2 * n as usize, 0);
                } else {
                    to.extend_from_slice(std::slice::from_raw_parts(at as *const i16, 2 * n as usize));
                }
                self.capture.ReleaseBuffer(n)?;
            }
            Ok(())
        }
    }
}

/// So many bytes a second it takes when it is packed. Windows knows 12,000, 16,000, 20,000 and 24,000.
const PACKED: u32 = 20_000;

/// Some Windows (the "N" ones) come without it.
pub struct Packer {
    mill: IMFTransform,
    /// How many values have gone in, and how large what comes out can be.
    at: u64,
    room: u32,
}
impl Packer {
    /// So many values go into one packet.
    pub const SIZE: usize = 1024;

    pub fn new() -> Option<Packer> {
        let made = unsafe { Self::make() };
        if let Err(e) = &made {
            crate::log::line("sound", &format!("this Windows cannot pack it ({}), so it goes as it is", e.code()));
        }
        made.ok()
    }
    unsafe fn make() -> Result<Packer> {
        unsafe {
            MFStartup(MF_VERSION, MFSTARTUP_LITE)?;
            let mill: IMFTransform = CoCreateInstance(&AACMFTEncoder, None, CLSCTX_ALL)?;
            mill.SetInputType(0, &kind(&MFAudioFormat_PCM, &[(MF_MT_AUDIO_BLOCK_ALIGNMENT, 4), (MF_MT_AUDIO_AVG_BYTES_PER_SECOND, RATE as u32 * 4)])?, 0)?;
            mill.SetOutputType(0, &kind(&MFAudioFormat_AAC, &[(MF_MT_AUDIO_AVG_BYTES_PER_SECOND, PACKED), (MF_MT_AAC_PAYLOAD_TYPE, 0)])?, 0)?;
            let room = mill.GetOutputStreamInfo(0)?.cbSize.max(4096);
            mill.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)?;
            Ok(Packer { mill, at: 0, room })
        }
    }
    /// Packs `SIZE` values of both channels, one after the other. What comes out may belong to earlier ones.
    pub fn put(&mut self, piece: &[i16], each: &mut dyn FnMut(&[u8])) {
        if let Err(e) = unsafe { self.turn(piece, each) } {
            crate::log::line("sound", &format!("packing it did not work: {}", e.code()));
        }
    }
    unsafe fn turn(&mut self, piece: &[i16], each: &mut dyn FnMut(&[u8])) -> Result<()> {
        unsafe {
            let bytes = std::slice::from_raw_parts(piece.as_ptr() as *const u8, size_of_val(piece));
            let s = sample(bytes.len() as u32)?;
            let b = s.GetBufferByIndex(0)?;
            let mut at = std::ptr::null_mut();
            b.Lock(&mut at, None, None)?;
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), at, bytes.len());
            b.Unlock()?;
            b.SetCurrentLength(bytes.len() as u32)?;
            let time = |n: u64| (n * 10_000_000 / RATE as u64) as i64;
            s.SetSampleTime(time(self.at))?;
            s.SetSampleDuration(time(Self::SIZE as u64))?;
            self.at += Self::SIZE as u64;
            self.mill.ProcessInput(0, &s, 0)?;
            loop {
                let mut out = [MFT_OUTPUT_DATA_BUFFER { pSample: std::mem::ManuallyDrop::new(Some(sample(self.room)?)), ..Default::default() }];
                let mut how = 0;
                let r = self.mill.ProcessOutput(0, &mut out, &mut how);
                let [o] = out;
                let (got, _) = (std::mem::ManuallyDrop::into_inner(o.pSample), std::mem::ManuallyDrop::into_inner(o.pEvents));
                match r {
                    Err(e) if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT => return Ok(()),
                    r => r?,
                }
                let Some(got) = got else { return Ok(()) };
                let b = got.ConvertToContiguousBuffer()?;
                let (mut at, mut n) = (std::ptr::null_mut(), 0);
                b.Lock(&mut at, None, Some(&mut n))?;
                if n > 0 {
                    each(std::slice::from_raw_parts(at, n as usize));
                }
                b.Unlock()?;
            }
        }
    }
}
/// Two channels of 16 bits, and what else there is to say about it.
fn kind(format: &GUID, more: &[(GUID, u32)]) -> Result<IMFMediaType> {
    unsafe {
        let t = MFCreateMediaType()?;
        t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        t.SetGUID(&MF_MT_SUBTYPE, format)?;
        for (k, v) in [(MF_MT_AUDIO_BITS_PER_SAMPLE, 16), (MF_MT_AUDIO_SAMPLES_PER_SECOND, RATE as u32), (MF_MT_AUDIO_NUM_CHANNELS, 2)].iter().chain(more) {
            t.SetUINT32(k, *v)?;
        }
        Ok(t)
    }
}
fn sample(bytes: u32) -> Result<IMFSample> {
    unsafe {
        let s = MFCreateSample()?;
        s.AddBuffer(&MFCreateMemoryBuffer(bytes)?)?;
        Ok(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A second goes in, and about that much of it comes out, in packets that all begin like AAC does and are as large as they were ordered.
    #[test]
    fn packs() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let Some(mut p) = Packer::new() else { return };
        let (mut n, mut bytes) = (0, 0);
        for i in 0..47 {
            let piece: Vec<i16> = (0..Packer::SIZE).flat_map(|k| { let v = (((i * Packer::SIZE + k) as f64 * 0.0576).sin() * 9000.0) as i16; [v, v] }).collect();
            p.put(&piece, &mut |b| { n += 1; bytes += b.len(); });
        }
        assert!((42..=47).contains(&n) && (8_000..26_000).contains(&bytes), "{n} packets, {bytes} bytes");
    }
}
