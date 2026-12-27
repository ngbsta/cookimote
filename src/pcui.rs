//! What the window on the PC shows and what its buttons do.
use crate::app::app;
use crate::{carry, log, plat};
use crate::util::Lock;
use crate::link::{In, Msg, Out};
use crate::local::ws::{Outbox, Reader};
use serde_json::{json, Value};
use std::io;
use std::net::TcpStream;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Instant;

/// What the QR code leads to: the page that finds this PC from anywhere. Without the internet it is the address in this network: a plain IP, because that works everywhere, and the
/// page then moves to the lasting name. The ticket in it pairs one phone, once. `new`: one that has not been on the screen for long.
pub fn link(new: bool) -> (String, bool) {
    let a = app();
    a.remote.link(new).map_or_else(|| (home_link(), true), |l| (l, false))
}
pub fn home_link() -> String {
    let a = app();
    let v = a.addresses();
    let base = v.iter().find(|x| !x.contains(".local")).or(v.first()).cloned().unwrap_or_default();
    format!("{base}/#t={}", a.tickets.current())
}

pub fn qr(text: &str) -> Value {
    // The cookie in the middle covers a few points of it. A long one makes do with less, so that its points stay large enough for a camera across the room.
    let spare = if text.len() > 100 { qrcodegen::QrCodeEcc::Medium } else { qrcodegen::QrCodeEcc::Quartile };
    match qrcodegen::QrCode::encode_text(text, spare) {
        Ok(q) => {
            let n = q.size();
            json!({"n": n, "m": (0..n * n).map(|i| if q.get_module(i % n, i / n) { '1' } else { '0' }).collect::<String>()})
        }
        Err(_) => Value::Null,
    }
}

pub fn state() -> Value {
    let a = app();
    let (seq, log) = a.events.list();
    // Right after the start the line to the internet needs a moment. Until then there is no code, rather than one that changes under the camera.
    let (l, local) = if a.remote.soon() { (String::new(), false) } else { link(false) };
    let code = a.code.get().as_ref().filter(|c| c.until > Instant::now() && c.tries > 0).map(|c| json!({"d": c.digits, "left": c.until.duration_since(Instant::now()).as_secs()}));
    json!({
        "t": "state", "lang": a.lang(), "skin": a.skin(), "seq": seq, "log": log,
        "phones": a.phones().iter().map(|s| json!({"id": s.device, "pc": s.is_pc(), "name": s.name(), "road": s.road().name(), "ms": s.ms.load(Ordering::Relaxed), "live": s.view.live()})).collect::<Vec<_>>(), "devices": a.device_list(), "late": a.late_ones(),
        "paired": a.cfg.get().paired, "host": *a.host.get(), "ports": *a.ports.get(), "addr": a.addresses(), "qr": if l.is_empty() { Value::Null } else { qr(&l) }, "local": local, "code": code, "number": a.remote.number(), "off": a.cfg.get().access.off, "power": a.power.json(),
        "auto": plat::autostart(), "wall": plat::firewall(), "remote": a.remote.state(), "net": a.nets.state(),
        "desk": a.cfg.get().devices.iter().filter(|d| d.pc.is_some()).map(|d| (d.id.clone(), a.desk.says(&d.id))).collect::<serde_json::Map<_, _>>(),
        "shares": crate::shares::window(), "sends": crate::send::window(), "came": crate::files::list(), "ask": crate::send::question(), "row": plat::row(), "tip": plat::row_tip(),
    })
}

/// The number of a window, as long as it is open.
fn number(o: &Arc<Outbox>) -> usize {
    Arc::as_ptr(o) as usize
}

/// The page in a window with the screen of another PC. It has a socket of its own and hears of nothing but that PC.
pub fn run_far(s: TcpStream, rest: Vec<u8>, id: &str) -> io::Result<()> {
    s.set_read_timeout(None)?;
    let out = Outbox::start(s.try_clone()?)?;
    app().fars.get().push((id.into(), out.clone()));
    struct Leave(String, Arc<Outbox>);
    impl Drop for Leave {
        fn drop(&mut self) {
            app().fars.get().retain(|f| !Arc::ptr_eq(&f.1, &self.1));
            app().far_over(&self.0);
            self.1.kill();
            crate::send::dropped(number(&self.1) as u64);
            carry::look(&self.0);
            app().windows_changed();
        }
    }
    let _leave = Leave(id.into(), out.clone());
    let mut r = Reader::new(s, out.clone(), rest);
    let a = app();
    let name = || a.device(id).map(|d| d.name).unwrap_or_default();
    keyboard(out.clone());
    out.json(&json!({"t": "pc", "p": a.device(id).map(|d| crate::mates::for_page(&d)), "me": plat::pc_name(), "at": crate::remote::own_places(), "by": number(&out), "lang": a.lang(), "skin": a.skin()}));
    carry::look(id);
    while let Some(m) = r.next()? {
        let Msg::Text(t) = m else { continue };
        let v: Value = serde_json::from_str(&t).unwrap_or_default();
        match v["t"].as_str().unwrap_or("") {
            // How its connection is. `size` is that of the screen over there, `show`: there is something to see now.
            "stands" => {
                let live = v["live"] == true;
                if a.desk.stands(id, live, v["ms"].as_u64().unwrap_or(0)) {
                    a.event(if live { "far-on" } else { "far-off" }, &[&name()]);
                    // From now on this one takes along what there is for that PC. Or what it has begun waits for the next one.
                    if live { plat::close_unseen(id) } else { crate::send::dropped(number(&out) as u64) }
                    carry::look(id);
                }
                if let (Some(w), Some(h)) = (v["size"][0].as_u64(), v["size"][1].as_u64()) {
                    plat::size_far(id, w, h);
                }
                if v["show"] == true {
                    plat::show_far(id);
                }
                a.windows_changed();
            }
            // It did not get there, and nobody has seen the window yet: the list says why.
            "failed" => {
                a.windows_say(&json!({"t": "failed", "id": id, "why": v["why"], "who": v["who"], "s": v["s"]}));
                plat::close_far(id, true);
            }
            // It stays open, but nobody wants a connection any more until somebody asks for one.
            "rests" => {
                a.far_over(id);
                a.windows_changed();
            }
            "call" => out.json(&json!({"t": "call", "v": a.desk.call(id).err().map(|n| n.says())})),
            // What its buttons do, and what went wrong in it.
            "small" => plat::small_far(id),
            "close" => plat::close_far(id, true),
            _ => about(id, &v, &out),
        }
    }
    Ok(())
}
/// Tells the page which layout the keyboard has in the window in front, now and whenever that changes. While somebody types into this page that is its own.
fn keyboard(to: Arc<Outbox>) {
    let _ = crate::util::forever("keyboard", 256, move || {
        let mut last = None;
        while !to.dead() {
            let now = plat::keyboard();
            if last.as_ref() != Some(&now) {
                to.json(&json!({"t": "keyboard", "v": now}));
                last = Some(now);
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    });
}
/// A page that nobody sees and that only carries files, see carry.rs.
pub fn run_unseen(s: TcpStream, rest: Vec<u8>, id: &str) -> io::Result<()> {
    s.set_read_timeout(None)?;
    let out = Outbox::start(s.try_clone()?)?;
    struct Leave(String, Arc<Outbox>);
    impl Drop for Leave {
        fn drop(&mut self) {
            self.1.kill();
            crate::send::dropped(number(&self.1) as u64);
            carry::ends(&self.0);
        }
    }
    let _leave = Leave(id.into(), out.clone());
    let mut r = Reader::new(s, out.clone(), rest);
    out.json(&json!({"t": "pc", "p": app().device(id).map(|d| crate::mates::for_page(&d)), "at": crate::remote::own_places(), "by": number(&out)}));
    carry::begins(id, &out);
    while let Some(m) = r.next()? {
        let Msg::Text(t) = m else { continue };
        let v: Value = serde_json::from_str(&t).unwrap_or_default();
        match v["t"].as_str().unwrap_or("") {
            "stands" => carry::stands(id, v["live"] == true),
            // It has nothing more to do, or it did not get there.
            "close" => plat::close_unseen(id),
            _ => about(id, &v, &out),
        }
    }
    Ok(())
}
/// What a page has to say about a paired PC, whichever window it is in.
fn about(id: &str, v: &Value, out: &Outbox) {
    let a = app();
    match v["t"].as_str().unwrap_or("") {
        "file" => crate::send::carried(v["id"].as_str().unwrap_or(""), v["do"].as_str().unwrap_or("")),
        "oops" => crate::log::line("remote", &format!("our window: {}", crate::log::harmless(v["v"].as_str().unwrap_or("")))),
        "keep" => a.mate(id, |d| {
            if let Some(m) = &mut d.pc {
                m.last = m.last.max(v["n"].as_u64().unwrap_or(0));
            }
        }),
        // It was there just now, and where.
        "been" => {
            let home = crate::remote::home_of(v["at"].as_str().and_then(|a| a.parse().ok()), &v["addr"]);
            a.mate(id, |d| {
                d.seen = crate::util::unix_ms();
                if let Some(m) = d.pc.as_mut().filter(|_| !home.at.is_empty()) {
                    m.home = home;
                }
            });
        }
        // Something that was chosen in its window, to be there again the next time.
        "look" => a.mate(id, |d| {
            if let (Some(m), Some(new)) = (&mut d.pc, v["v"].as_object()) {
                m.keep(new);
            }
        }),
        "lost" => a.lost(id),
        "missing" => out.json(&json!({"t": "missing", "v": a.remote.missing()})),
        _ => {}
    }
}

pub fn run(s: TcpStream, rest: Vec<u8>) -> io::Result<()> {
    s.set_read_timeout(None)?;
    let out = Outbox::start(s.try_clone()?)?;
    app().windows.get().push(out.clone());
    struct Leave(Arc<Outbox>);
    impl Drop for Leave {
        fn drop(&mut self) {
            app().windows.get().retain(|x| !Arc::ptr_eq(x, &self.0));
            app().remote.give_up(number(&self.0));
            app().drop_code(number(&self.0));
            self.0.kill();
        }
    }
    let _leave = Leave(out.clone());
    app().windows_changed();
    let mut r = Reader::new(s, out.clone(), rest);
    while let Some(m) = r.next()? {
        if let Msg::Text(t) = m {
            command(&serde_json::from_str(&t).unwrap_or_default(), &out);
        }
    }
    Ok(())
}

fn command(v: &Value, out: &Arc<Outbox>) {
    let a = app();
    let text = |k: &str| v[k].as_str().unwrap_or_default();
    match v["t"].as_str().unwrap_or("") {
        "lang" => return a.speak(v["v"].as_str().unwrap_or_default()),
        "skin" => return a.wear(v["v"].as_str().unwrap_or_default()),
        "auto" => {
            if !plat::set_autostart(v["v"].as_bool().unwrap_or(false)) {
                a.events.add("auto-failed", &[]);
            }
            a.tell_phones(|| json!({"t": "boot", "v": plat::boot()}));
        }
        // Asked for every other second while the window can be seen.
        "ms" => {
            out.json(&json!({"t": "ms", "l": a.phones().iter().map(|s| s.ms.load(Ordering::Relaxed)).collect::<Vec<_>>()}));
            // The QR code on the screen has had its time.
            if v["soon"] != true && !a.remote.stale().unwrap_or_else(|| a.tickets.stale()) {
                return;
            }
        }
        "code" => {
            a.new_code(number(out));
        }
        "nocode" => return a.drop_code(number(out)),
        // The password of this PC. It is only told when somebody wants to see it.
        "password" => {
            let new = match text("do") {
                "show" => Ok(()),
                "invent" => return out.json(&json!({"t": "password", "new": crate::access::invent()})),
                "off" => {
                    a.cfg.get().access.off = v["v"] == true;
                    a.remote.password_changed();
                    a.save();
                    a.windows_changed();
                    return;
                }
                _ => a.cfg.get().access.choose(text("v"), &plat::pc_name()),
            };
            if new.is_ok() && text("do") != "show" {
                a.remote.password_changed();
                a.save();
                log::line("window", "the password of this PC is another one now");
            }
            return out.json(&json!({"t": "password", "v": a.cfg.get().access.password(), "no": new.err()}));
        }
        "net" => return a.nets.answer(v["v"] == true),
        "allow" => return a.remote.allow(v["v"] == true, v["n"].as_str()),
        // ---- other PCs ----
        // Two of them become each other's: our card, whether the other one is in this house, and what came of it. See remote/pairing.rs.
        "mate" => {
            let at = v["at"].as_str().and_then(|a| a.parse().ok());
            let said = match text("do") {
                "begin" => json!(a.remote.begin(number(out), text("hub"), text("pc"))),
                "sure" => json!(at.is_some_and(|x| a.nets.router_of(x).is_some())),
                "keep" => json!(a.remote.keep(number(out), &v["card"], text("slot"), v["n"].as_u64().unwrap_or(0), at)),
                _ => return a.remote.give_up(number(out)),
            };
            out.json(&json!({"t": "mate", "v": said}));
            if text("do") != "keep" {
                return;
            }
        }
        // What is needed to ask them whether they are there.
        "pcs" => {
            let l: Vec<Value> = a.cfg.get().devices.iter().filter(|d| d.pc.is_some()).map(crate::mates::for_page).collect();
            return out.json(&json!({"t": "pcs", "l": l}));
        }
        "keep" | "lost" | "missing" => return about(text("id"), v, out),
        // The page has asked it. If something waits for that PC, this is the moment.
        "online" => return carry::is_there(text("id")),
        "connect" => match a.desk.call(text("id")) {
            // Its window may still be there from the last time, and only say why that is over.
            Ok(()) if a.fars.get().iter().any(|f| f.0 == text("id")) => {
                a.far_say(text("id"), &json!({"t": "again", "take": v["take"]}));
                plat::show_far(text("id"));
            }
            Ok(()) => plat::open_far(text("id"), v["take"] == true),
            Err(no) => {
                let mut no = no.says();
                (no["t"], no["id"], no["why"]) = (json!("failed"), v["id"].clone(), json!("here"));
                return out.json(&no);
            }
        },
        "front" => return plat::show_far(text("id")),
        "stop" => {
            a.far_over(text("id"));
            plat::close_far(text("id"), false);
        }
        // It may come back whenever somebody there wants it to, but not by itself.
        "cut" => a.phones().iter().filter(|s| s.device == text("id")).for_each(|s| s.dismiss("cut")),
        // The address is ours: whoever says that this version is no longer safe does not get to say where the next one is.
        "get" => {
            plat::open(crate::app::RELEASES);
        }
        "forget" => a.forget_all(),
        "remove" => return a.forget(v["id"].as_str().unwrap_or_default()),
        "rename" => return a.rename(v["id"].as_str().unwrap_or_default(), v["v"].as_str().unwrap_or_default()),
        "inbox" => {
            let d = plat::inbox();
            let _ = std::fs::create_dir_all(&d);
            plat::open(&d.to_string_lossy());
        }
        // Files for a phone: choose some, say for which device, take one back.
        "pick" => return plat::pick_files(),
        // Which folders a phone may look into. Nobody else can say that.
        "share" => match text("do") {
            "add" => return plat::pick_folder(),
            "remove" => return crate::shares::remove(text("id")),
            _ => return crate::shares::turn(text("id"), v["v"] == true),
        },
        "to" => return crate::send::choose(v["id"].as_str()),
        "unsend" => return crate::send::cancel(v["id"].as_str().unwrap_or_default()),
        "again" => crate::send::again(text("id")),
        "show" => return crate::files::show(text("id")),
        "row" => {
            let on = v["v"] == true;
            if plat::set_row(on, a.lang()) {
                a.cfg.get().no_menu = !on;
                a.save();
            } else {
                a.events.add("row-failed", &[]);
            }
        }
        "cancel" => a.power.cancel(),
        "wall" => plat::fix_firewall(),
        _ => return,
    }
    a.windows_changed();
}
