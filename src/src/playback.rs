use super::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{MediaMetadata, MediaMetadataInit, MediaSessionAction as Act};
pub fn catalog() {
    let locale = app(|a| lang(a.p.lang));
    spawn_local(async move {
        let result = invoke("api", json!({"kind":"catalog","id":0,"n":0,"lang":locale})).await;
        app(|a| {
            if lang(a.p.lang) != locale {
                return;
            }
            match result {
                Ok(v)
                    if !list(&v).is_empty()
                        && list(&v)
                            .iter()
                            .all(|r| r["id"].is_u64() && r["coverage"]["surahs"].is_array()) =>
                {
                    a.rec = v;
                    a.online_catalog = true;
                }
                Err(e) if e == "rate" => {
                    a.note("Please wait before refreshing|انتظر قبل التحديث|কিছুক্ষণ পর চেষ্টা করুন")
                }
                _ => a.online_catalog = false,
            }
            a.draw()
        })
    })
}
pub fn download(t: Track) {
    spawn_local(async move {
        let result = invoke("download", json!({"url":t.url})).await;
        app(|a| {
            match result{
 Ok(path) if path.is_string()=>{a.remember(&t);a.p.offline.insert(t.key,st(&path).into());a.save();a.stage();a.note(DONE)}
 _=>a.note("Download failed. Check connection and space.|تعذّر التنزيل. تحقق من الاتصال والمساحة.|ডাউনলোড হয়নি। সংযোগ বা জায়গা পরীক্ষা করুন।")
 }
        })
    })
}
pub fn forget(t: Track, path: String) {
    spawn_local(async move {
        let result = invoke("remove_copy", json!({"path":path})).await;
        app(|a| {
            if result.is_err() {
                a.note("Cannot remove this copy|تعذر حذف النسخة|কপি মুছতে সমস্যা হয়েছে");
                return;
            }
            a.p.offline.remove(&t.key);
            if t.key.starts_with("local-") {
                a.p.tracks.remove(&t.key);
                a.p.fav.retain(|k| k != &t.key);
                a.p.recent.retain(|k| k != &t.key);
                a.p.queue.retain(|k| k != &t.key);
                a.p.position.remove(&t.key);
                a.p.marks.remove(&t.key);
                for v in a.p.lists.values_mut() {
                    v.retain(|k| k != &t.key)
                }
                if a.p.current == t.key {
                    a.p.current.clear()
                }
            }
            a.save();
            a.draw();
        })
    })
}
pub fn import(kind: String) {
    spawn_local(async move {
        let result = invoke("import_files", json!({})).await;
        app(|a| {
            if let Ok(files) = result {
                for f in list(&files) {
                    let t = Track {
                        key: format!("local-{}", st(&f["id"])),
                        title: st(&f["title"]).replace('|', " "),
                        by: a.t(LOCAL).into(),
                        kind: kind.clone(),
                        ..Default::default()
                    };
                    a.remember(&t);
                    a.p.offline.insert(t.key, st(&f["path"]).to_string());
                }
                a.save();
                a.draw()
            } else {
                a.note("Import failed|تعذّر الاستيراد|যোগ করা যায়নি")
            }
        })
    })
}
fn media_available() -> bool {
    js_sys::Reflect::has(&window().navigator(), &"mediaSession".into()).unwrap_or(false)
}
pub fn media_keys() {
    if !media_available() {
        return;
    }
    let media = window().navigator().media_session();
    for (action, cmd) in [
        (Act::Play, "play"),
        (Act::Pause, "pause"),
        (Act::Previoustrack, "prev"),
        (Act::Nexttrack, "next"),
        (Act::Seekforward, "forward"),
        (Act::Seekbackward, "back"),
    ] {
        let cb = Closure::<dyn FnMut()>::new(move || {
            app(|a| match cmd {
                "play" if audio().paused() => a.toggle_audio(),
                "pause" => {
                    let _ = audio().pause();
                }
                "prev" => a.step(false),
                "next" => a.step(true),
                "forward" => seek(10.),
                "back" => seek(-10.),
                _ => (),
            })
        });
        if let Ok(handler) = js_sys::Reflect::get(&media, &"setActionHandler".into()) {
            if handler
                .unchecked_into::<js_sys::Function>()
                .call2(&media, &JsValue::from(action), cb.as_ref())
                .is_ok()
            {
                cb.forget()
            }
        }
    }
}
pub fn seek(delta: f64) {
    let audio = audio();
    if audio.duration().is_finite() {
        audio.set_current_time((audio.current_time() + delta).clamp(0., audio.duration()))
    }
}
fn start_audio(seq: u32) {
    let result = audio().play();
    spawn_local(async move {
        if let Ok(p) = result {
            if JsFuture::from(p).await.is_ok() {
                return;
            }
        }
        app(|a| {
            if a.seq == seq && audio().paused() {
                a.loading = false;
                a.active = false;
                a.deck();
                a.failure()
            }
        })
    });
}
pub fn active_ayah(timing: &Value, ms: f64) -> i64 {
    let rows = list(&timing["ayahs"]);
    let idx = rows.partition_point(|row| row[1].as_f64().unwrap_or(f64::MAX) <= ms);
    if idx == 0 {
        return -2;
    }
    let r = &rows[idx - 1];
    if ms < r[2].as_f64().unwrap_or_default() {
        r[0].as_i64().unwrap_or(-2)
    } else {
        -2
    }
}
impl App {
    pub fn failure(&mut self) {
        self.loading = false;
        self.active = false;
        self.loading_since = 0.;
        self.deck();
        self.notice_until = js_sys::Date::now() + 25000.;
        html(
            "notice",
            &format!(
                "{} {}",
                self.t(FAIL),
                btn("retry", self.t("Retry|إعادة المحاولة|আবার চেষ্টা"))
            ),
        );
    }
    pub fn progress(&mut self) {
        let t = audio().current_time();
        if !self.loading
            && t.is_finite()
            && t > 0.
            && audio().duration().is_finite()
            && !self.p.current.is_empty()
        {
            self.p.position.insert(self.p.current.clone(), t);
        }
    }
    pub fn start(&mut self, t: Track, offset: f64) {
        self.progress();
        self.seq += 1;
        self.remember(&t);
        self.p.current = t.key.clone();
        self.loading = true;
        self.active = false;
        self.timing = Value::Null;
        self.variants = Value::Null;
        self.verse = -2;
        let sound = audio();
        let _ = sound.pause();
        let local = self.p.offline.get(&t.key).map(|p| asset(p));
        let seq = self.seq;
        if media_available() {
            let info = MediaMetadataInit::new();
            info.set_title(&t.label(self));
            info.set_artist(&t.by);
            info.set_album("saut.");
            if let Ok(m) = MediaMetadata::new_with_init(&info) {
                window().navigator().media_session().set_metadata(Some(&m))
            }
        }
        if t.n > 0 {
            let args = json!({"id":t.rid,"n":t.n,"lang":lang(self.p.lang),"kind":"time"});
            let timed = self.edition(t.rid)["has_ayah_timings"]
                .as_bool()
                .unwrap_or(false);
            self.waiting_text = true;
            let edition = st(&self.edition(t.rid)["riwayahs"][0]["code"]).to_owned();
            let quality = self.p.quality.clone();
            let local_copy = local.is_some();
            spawn_local(async move {
                let mut times = if timed {
                    invoke("api", args.clone()).await.unwrap_or(Value::Null)
                } else {
                    Value::Null
                };
                if list(&times["ayahs"]).is_empty() && !edition.is_empty() {
                    let mut req = args.clone();
                    req["kind"] = json!(format!("text:{edition}"));
                    if let Ok(words) = invoke("api", req).await {
                        let lines = list(&words["ayahs"])
                            .iter()
                            .map(|row| {
                                let line = list(&row[1])
                                    .iter()
                                    .map(|word| st(&word[1]))
                                    .collect::<Vec<_>>()
                                    .join(" ");
                                json!([row[0], null, null, line])
                            })
                            .collect::<Vec<_>>();
                        times = json!({"ayahs":lines,"untimed":true});
                    }
                }
                app(|a| {
                    if a.seq == seq {
                        a.waiting_text = false;
                        a.timing = times;
                        if a.view == "reader" {
                            a.stage()
                        }
                    }
                });
                let mut request = args;
                request["kind"] = json!("files");
                if let Ok(files) = invoke("api", request).await {
                    app(|a| {
                        if a.seq == seq && !local_copy {
                            a.variants = files["files"].clone();
                            if !quality.is_empty()
                                && quality != "original"
                                && !st(&a.variants[&quality]["url"]).is_empty()
                                && a.p.quality == quality
                            {
                                let url = st(&a.variants[&quality]["url"]).to_string();
                                if audio().src() != url && !audio().paused() {
                                    a.source(&url, audio().current_time());
                                }
                            }
                        }
                    })
                }
            });
        }
        self.source(local.as_deref().unwrap_or(&t.url), offset);
        self.deck();
        self.stage();
        self.save();
    }
    pub fn source(&mut self, url: &str, offset: f64) {
        let sound = audio();
        text("notice", "");
        self.loading_since = js_sys::Date::now();
        self.pending = offset;
        self.loading = true;
        sound.set_src(url);
        sound.set_playback_rate(self.p.speed.unwrap_or(1.));
        start_audio(self.seq);
    }
    pub fn toggle_audio(&mut self) {
        if audio().src().is_empty() || audio().error().is_some() {
            if let Some(t) = self
                .current()
                .or_else(|| self.chapters(self.p.rec).first().cloned())
            {
                if self.p.queue.is_empty() {
                    let items = self.chapters(self.p.rec);
                    self.queue(&items)
                }
                let offset = self.p.position.get(&t.key).copied().unwrap_or_default();
                self.start(t, offset)
            }
        } else if audio().paused() {
            start_audio(self.seq)
        } else {
            let _ = audio().pause();
        }
    }
    pub fn queue(&mut self, items: &[Track]) {
        self.p.queue = items.iter().map(|t| t.key.clone()).collect();
        for t in items {
            self.remember(t)
        }
    }
    pub fn step(&mut self, next: bool) {
        let q = &self.p.queue;
        if q.is_empty() {
            return;
        }
        let idx = q
            .iter()
            .position(|k| k == &self.p.current)
            .unwrap_or(if next { q.len() - 1 } else { 0 });
        let target = if next {
            (idx + 1) % q.len()
        } else {
            (idx + q.len() - 1) % q.len()
        };
        if let Some(t) = self.p.tracks.get(&q[target]).cloned() {
            self.start(t, 0.)
        }
    }
    pub fn ended(&mut self) {
        self.p.position.remove(&self.p.current);
        self.active = false;
        self.loading = true;
        if self.until < 0. {
            self.until = 0.
        } else if self.repeat == 2 {
            if let Some(t) = self.current() {
                self.start(t, 0.);
                return;
            }
        } else if !self.p.queue.is_empty()
            && (self.repeat == 1 || self.p.queue.last() != Some(&self.p.current))
        {
            self.step(true);
            return;
        }
        self.loading = false;
        audio().set_current_time(0.);
        self.save();
        self.deck();
        self.stage()
    }
    pub fn tick(&mut self) {
        let now = js_sys::Date::now();
        if self.loading && self.loading_since > 0. && now - self.loading_since > 20000. {
            let _ = audio().pause();
            self.failure();
        }
        if self.notice_until > 0. && now >= self.notice_until {
            self.notice_until = 0.;
            text("notice", "")
        }
        if self.until > 0. && now >= self.until {
            self.until = 0.;
            let _ = audio().pause();
            self.deck()
        }
        if self.until != 0. {
            text(
                "timer",
                &if self.until < 0. {
                    self.t("End|النهاية|শেষ").into()
                } else {
                    fmt((self.until - now) / 1000.)
                },
            )
        }
        let pos = audio().current_time();
        let len = audio().duration();
        text("pos", &fmt(pos));
        text(
            "length",
            &if len.is_finite() {
                fmt(len)
            } else if len.is_infinite() {
                "LIVE".into()
            } else {
                "–:–".into()
            },
        );
        input("seek").set_disabled(!len.is_finite());
        if len.is_finite() {
            input("seek").set_max(&len.to_string());
            input("seek").set_value_as_number(pos)
        }
        let n = active_ayah(&self.timing, pos * 1000.);
        if n != self.verse {
            for (v, active) in [(self.verse, false), (n, true)] {
                if let Some(e) = doc().get_element_by_id(&format!("ayah{v}")) {
                    let _ = e.class_list().toggle_with_force("active", active);
                }
            }
            self.verse = n;
        }
        if self.active && now - self.last_save > 5000. {
            self.progress();
            self.save();
            self.last_save = now;
        }
    }
}
