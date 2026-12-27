//! Other PCs that are paired with this one. How such a PC comes to us stands in the list of devices, as for any phone (devices.rs); how we come to it stands here. Either can be missing:
//! whoever types the number and the password of a PC can come to that one, and it cannot come back. When the two are parted, both ways go.
//!
//! They are kept in a file of their own beside the settings, because versions before 3.3 throw away whatever they do not know in there. So somebody can go back to one of those
//! and come again, and nothing is lost.
use crate::config;
use crate::devices::{Device, Secret};
use crate::remote::Pair;
use crate::util::{hex, unhex, Lock};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io;
use std::path::Path;
use std::sync::Mutex;

/// The number of the conversation between two PCs. It counts up whenever that changes, also from one pre-release to the next: then the older one has to be updated.
pub const TALK: u64 = 3;
const FILE: &str = "pcs.json";

/// How we come to another PC, and how its window was last.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Mate {
    /// Our own keys for it, first the private one. Empty if we have no way there.
    pub me: Secret,
    /// Its public key. That is also how it is known again.
    pub key: String,
    pub hub: String,
    /// Our place there.
    pub slot: String,
    /// The number of our last letter.
    pub last: u64,
    pub home: Home,
    /// What was chosen in its window, and where that stood.
    pub window: Value,
}
/// Where it was in this house: behind which router, and at which addresses there.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub net: String,
    pub at: Vec<String>,
}
impl Mate {
    pub fn new(me: &Pair, key: &str, hub: &str, slot: &str) -> Mate {
        Mate { me: Secret::new(hex(&me.private) + &hex(&me.public)), key: key.into(), hub: hub.into(), slot: slot.into(), ..Default::default() }
    }
    /// One that comes to us, and that we cannot come to.
    pub fn who_comes(key: &str, hub: &str) -> Mate {
        Mate { key: key.into(), hub: hub.into(), ..Default::default() }
    }
    /// Whether we can come to it.
    pub fn is_open(&self) -> bool {
        !self.me.get().is_empty()
    }
    /// Remembers something about its window, next to what is there already.
    pub fn keep(&mut self, new: &serde_json::Map<String, Value>) {
        if !self.window.is_object() {
            self.window = json!({});
        }
        if let Some(o) = self.window.as_object_mut() {
            o.extend(new.clone());
        }
    }
    pub fn pair(&self) -> Option<Pair> {
        let b = unhex(self.me.get())?;
        let (private, public) = b.split_first_chunk::<32>()?;
        Some(Pair { private: *private, public: public.try_into().ok()? })
    }
}

#[derive(Serialize, Deserialize)]
struct Entry {
    #[serde(flatten)]
    device: Device,
    pc: Mate,
}
/// `own` is the public key by which the others know this PC. If it is another one now, none of them finds the way here any more.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    own: String,
    l: Vec<Entry>,
    /// Where the sign was last that says who controls this PC.
    sign: Option<[i32; 2]>,
}

/// The paired PCs as they are on the disk, and where the sign is to be. An error means that they are there, but cannot be read right now.
pub fn load(dir: &Path, own: &str) -> io::Result<(Vec<Device>, Option<[i32; 2]>)> {
    let b = match config::patient(|| std::fs::read(dir.join(FILE))) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((Vec::new(), None)),
        r => r?,
    };
    let mut k: Kept = serde_json::from_slice(&b).unwrap_or_default();
    if k.own != own {
        k.l.clear();
    }
    let l = k.l.into_iter().filter(|e| e.pc.pair().is_some() || !e.device.far.is_empty()).map(|e| Device { pc: Some(e.pc), ..e.device }).collect();
    Ok((l, k.sign))
}
/// Writes them down, if that is anything new.
pub fn save(dir: &Path, own: &str, devices: &[Device], sign: Option<[i32; 2]>) -> io::Result<()> {
    static LAST: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    let l: Vec<Entry> = devices.iter().filter_map(|d| Some(Entry { pc: d.pc.clone()?, device: d.clone() })).collect();
    if l.is_empty() && !dir.join(FILE).exists() {
        return Ok(());
    }
    let text = serde_json::to_vec_pretty(&Kept { own: own.into(), l, sign }).unwrap_or_default();
    let mut last = LAST.get();
    if *last != text {
        config::write_as(dir, FILE, &text)?;
        *last = text;
    }
    Ok(())
}

/// What the page of a window needs to come to this PC. Its keys only ever go to a window of our own, and only while that is open.
pub fn for_page(d: &Device) -> Value {
    let Some((m, pair)) = d.pc.as_ref().and_then(|m| Some((m, m.pair()?))) else { return Value::Null };
    json!({
        "id": d.id, "name": d.name, "hub": m.hub, "slot": m.slot, "pc": m.key, "n": m.last, "used": d.seen, "window": m.window,
        "me": crate::remote::jwk(&pair),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::remote::Far;

    fn folder() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("cookimote-pcs-{}", hex(&crate::util::random::<4>())))
    }
    fn a_pc(name: &str) -> Device {
        let far = Far { slot: "s".into(), key: "k".into(), used: 1, last: 5, untried: false };
        Device { id: name.to_lowercase(), name: name.into(), far: vec![far], pc: Some(Mate::new(&Pair::new().unwrap(), "their key", "their hub", "our slot")), ..Default::default() }
    }

    #[test]
    fn kept_apart_from_the_phones() {
        let d = folder();
        let mut c = Config::load(&d).unwrap();
        c.devices.push(a_pc("Desk"));
        c.save(&d).unwrap();
        let settings = std::fs::read_to_string(Config::file(&d)).unwrap();
        assert!(!settings.contains("Desk") && std::fs::read_to_string(d.join(FILE)).unwrap().contains("Desk"));
        let again = Config::load(&d).unwrap();
        let pc = again.devices[0].pc.as_ref().unwrap();
        assert!(again.devices.len() == 1 && pc.pair() == c.devices[0].pc.as_ref().unwrap().pair() && pc.hub == "their hub" && again.devices[0].far[0].last == 5);
        // An older version was here in between: it has written its settings and knows nothing of the other file.
        std::fs::write(Config::file(&d), &settings).unwrap();
        assert_eq!(Config::load(&d).unwrap().devices.len(), 1);
        // The settings are gone, and with them the key by which the others know this PC.
        std::fs::remove_file(Config::file(&d)).unwrap();
        assert!(Config::load(&d).unwrap().devices.is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn the_last_one_leaves_an_empty_list() {
        let d = folder();
        let mut c = Config::load(&d).unwrap();
        c.devices.push(a_pc("Desk"));
        c.save(&d).unwrap();
        c.devices.clear();
        c.save(&d).unwrap();
        assert!(Config::load(&d).unwrap().devices.is_empty() && !std::fs::read_to_string(d.join(FILE)).unwrap().contains("Desk"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
