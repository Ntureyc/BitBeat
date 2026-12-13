use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{cell::RefCell, collections::BTreeMap};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::spawn_local;
use web_sys::{Element, HtmlAudioElement, HtmlInputElement};
mod view;
use view::*;
mod playback;
use playback::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch,js_namespace=["window","__TAURI__","core"], js_name=invoke)]
    async fn call(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace=["window","__TAURI__","core"],js_name=convertFileSrc)]
    fn asset(path: &str) -> String;
}
async fn invoke(cmd: &str, arg: Value) -> Result<Value, String> {
    let args = arg
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|e| e.to_string())?;
    let val = call(cmd, args)
        .await
        .map_err(|e| e.as_string().unwrap_or_default())?;
    serde_wasm_bindgen::from_value(val).map_err(|e| e.to_string())
}
fn window() -> web_sys::Window {
    web_sys::window().unwrap()
}
fn doc() -> web_sys::Document {
    window().document().unwrap()
}
fn el(id: &str) -> Element {
    doc().get_element_by_id(id).unwrap()
}
fn audio() -> HtmlAudioElement {
    el("audio").unchecked_into()
}
fn input(id: &str) -> HtmlInputElement {
    el(id).unchecked_into()
}
fn popup() -> web_sys::HtmlDialogElement {
    el("popup").unchecked_into()
}
fn html(id: &str, body: &str) {
    el(id).set_inner_html(body)
}
fn text(id: &str, body: &str) {
    el(id).set_text_content(Some(body))
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn st(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn fmt(t: f64) -> String {
    let n = t as u32;
    format!("{}:{:02}", n / 60, n % 60)
}
fn lang(i: usize) -> &'static str {
    ["en", "ar", "bn"][i.min(2)]
}
fn tr(i: usize, s: &str) -> &str {
    s.split('|').nth(i).unwrap_or(s)
}
fn toggle(v: &mut Vec<String>, key: &str) {
    if v.iter().any(|k| k == key) {
        v.retain(|k| k != key)
    } else {
        v.insert(0, key.into())
    }
}
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Track {
    key: String,
    title: String,
    by: String,
    url: String,
    kind: String,
    #[serde(default)]
    rid: u32,
    #[serde(default)]
    n: u32,
}
impl Track {
    fn live(&self) -> bool {
        self.url.contains("backup.qurango.net/")
    }
    fn label(&self, a: &App) -> String {
        if self.n > 0 {
            a.chapter(self.n)
        } else {
            tr(a.p.lang, &self.title).into()
        }
    }
}
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved {
    lang: usize,
    dark: bool,
    rec: u32,
    quality: String,
    vol: Option<f64>,
    speed: Option<f64>,
    recent: Vec<String>,
    fav: Vec<String>,
    lists: BTreeMap<String, Vec<String>>,
    marks: BTreeMap<String, Vec<u32>>,
    position: BTreeMap<String, f64>,
    offline: BTreeMap<String, String>,
    tracks: BTreeMap<String, Track>,
    queue: Vec<String>,
    current: String,
}
struct App {
    p: Saved,
    rec: Value,
    names: Vec<Vec<String>>,
    voices: Value,
    lessons: Vec<(String, String)>,
    view: String,
    query: String,
    page: usize,
    shown: Vec<Track>,
    profile: String,
    choice: String,
    repeat: u8,
    until: f64,
    seq: u32,
    timing: Value,
    variants: Value,
    verse: i64,
    pending: f64,
    loading_since: f64,
    waiting_text: bool,
    last_save: f64,
    active: bool,
    menu: String,
    loading: bool,
    online_catalog: bool,
    notice_until: f64,
}
impl Default for App {
    fn default() -> Self {
        Self {
            p: Saved {
                rec: 1,
                ..Default::default()
            },
            rec: serde_json::from_str(include_str!("../data/recitations.json")).unwrap(),
            names: serde_json::from_str(include_str!("../data/surahs.json")).unwrap(),
            voices: serde_json::from_str(include_str!("../data/voices.json")).unwrap(),
            lessons: serde_json::from_str(include_str!("../data/tafsir.json")).unwrap(),
            view: "home".into(),
            query: String::new(),
            page: 0,
            shown: vec![],
            profile: String::new(),
            choice: String::new(),
            repeat: 0,
            until: 0.,
            seq: 0,
            timing: Value::Null,
            variants: Value::Null,
            verse: -2,
            pending: 0.,
            loading_since: 0.,
            waiting_text: false,
            last_save: 0.,
            active: false,
            menu: String::new(),
            loading: false,
            online_catalog: false,
            notice_until: 0.,
        }
    }
}
thread_local! {static APP:RefCell<App>=RefCell::new(App::default());}
fn app<T>(f: impl FnOnce(&mut App) -> T) -> T {
    APP.with(|s| f(&mut s.borrow_mut()))
}
impl App {
    fn t<'a>(&self, s: &'a str) -> &'a str {
        tr(self.p.lang, s)
    }
    fn save(&self) {
        if let Ok(Some(s)) = window().local_storage() {
            if s.set_item("saut.v1", &serde_json::to_string(&self.p).unwrap())
                .is_err()
            {
                text("notice", self.t("Storage full|التخزين ممتلئ|স্টোরেজ পূর্ণ"))
            }
        }
    }
    fn note(&mut self, s: &str) {
        text("notice", self.t(s));
        self.notice_until = js_sys::Date::now() + 4800.;
    }
    fn current(&self) -> Option<Track> {
        self.p.tracks.get(&self.p.current).cloned()
    }
    fn chapter(&self, n: u32) -> String {
        self.names[self.p.lang]
            .get(n.saturating_sub(1) as usize)
            .cloned()
            .unwrap_or_default()
    }
    fn edition(&self, id: u32) -> &Value {
        list(&self.rec)
            .iter()
            .find(|v| v["id"] == id)
            .unwrap_or(&self.rec[0])
    }
    fn chapters(&self, id: u32) -> Vec<Track> {
        let r = self.edition(id);
        list(&r["coverage"]["surahs"])
            .iter()
            .filter_map(|val| {
                let n = val.as_u64()? as u32;
                if !(1..=114).contains(&n) {
                    return None;
                }
                let rid = r["id"].as_u64()? as u32;
                let url = format!(
                    "{}{}",
                    st(&r["audio"]["base"]),
                    st(&r["audio"]["files"]["original"]).replace("{surah:03d}", &format!("{n:03}"))
                );
                Some(Track {
                    key: format!("q{rid}-{n}"),
                    title: self.chapter(n),
                    by: st(&r["reciter"]["name"]).into(),
                    url,
                    kind: "quran".into(),
                    rid,
                    n,
                })
            })
            .collect()
    }
    fn extras(&self) -> Vec<Track> {
        let mut v: Vec<Track> = list(&self.voices)
            .iter()
            .enumerate()
            .map(|(i, r)| Track {
                key: format!("v{i}"),
                title: st(&r["title"]).into(),
                by: st(&r["artist"]).into(),
                url: st(&r["audio_url"]).into(),
                kind: if i == 1 { "dua" } else { "nasheed" }.into(),
                ..Default::default()
            })
            .collect();
        for (id, title, kind) in [
            (
                "athkar_sabah",
                "Morning adhkar|أذكار الصباح|সকালের যিকির",
                "dua",
            ),
            (
                "athkar_masa",
                "Evening adhkar|أذكار المساء|সন্ধ্যার যিকির",
                "dua",
            ),
            (
                "alanbiya",
                "Stories of the Prophets|قصص الأنبياء|নবীদের কাহিনি",
                "talk",
            ),
            (
                "almukhtasar_fi_alsiyra",
                "Prophetic biography|السيرة النبوية|নবীজির জীবনী",
                "talk",
            ),
        ] {
            v.push(Track {
                key: id.into(),
                title: title.into(),
                by: "MP3Quran · Radio".into(),
                url: format!("https://backup.qurango.net/radio/{id}"),
                kind: kind.into(),
                ..Default::default()
            });
        }
        let episodes: Value = serde_json::from_str(include_str!("../data/podcasts.json")).unwrap();
        for e in list(&episodes) {
            v.push(Track {
                key: format!("episode-{}", st(&e["id"])),
                title: st(&e["title"]).into(),
                by: "Hashem Nabil · Read Alfurqan".into(),
                url: st(&e["url"]).into(),
                kind: "pod".into(),
                ..Default::default()
            });
        }
        v.extend(self.lessons.iter().map(|(title, url)| Track {
            key: format!("tf{}", url.rsplit('/').next().unwrap()),
            title: title.clone(),
            by: "تفسير الطبري · MP3Quran".into(),
            url: url.clone(),
            kind: "talk".into(),
            ..Default::default()
        }));
        v.extend(
            self.p
                .tracks
                .values()
                .filter(|t| t.key.starts_with("local-"))
                .cloned(),
        );
        v
    }
    fn resolve_keys(&self, keys: &[String]) -> Vec<Track> {
        keys.iter()
            .filter_map(|k| self.p.tracks.get(k).cloned())
            .collect()
    }
    fn remember(&mut self, t: &Track) {
        self.p.tracks.insert(t.key.clone(), t.clone());
    }
    fn nav(&mut self, name: &str) {
        self.view = name.into();
        self.query.clear();
        input("find").set_value("");
        self.page = 0;
        el("main").set_scroll_top(0.);
        self.draw()
    }
}
impl App {
    fn choose_list(&self) {
        let mut b = String::from("<div class='group'>");
        for (i, key) in self.p.lists.keys().enumerate() {
            b += &btn(&format!("put:{i}"), key)
        }
        b += &btn("newadd", self.t("New playlist|قائمة جديدة|নতুন প্লেলিস্ট"));
        self.modal(self.t(NAV[9].1), &(b + "</div>"))
    }
    fn profile_card(&self, id: u32) {
        let r = self.edition(id);
        let items = list(&self.rec)
            .iter()
            .filter(|v| v["reciter"]["id"] == r["reciter"]["id"])
            .map(|v| {
                let title = format!(
                    "{} · {} · {} / 114",
                    st(&v["riwayahs"][0]["name"]),
                    self.style_name(st(&v["style"])),
                    list(&v["coverage"]["surahs"]).len()
                );
                btn(&format!("rec:{}", v["id"]), &title)
            })
            .collect::<String>();
        self.modal(
            st(&r["reciter"]["name"]),
            &format!("<p>MP3Quran</p><div class='group'>{items}</div>"),
        )
    }
    fn rights(&self, one: Option<&Track>) {
        let mut b = String::new();
        if one.is_none() || one.is_some_and(|t| t.url.contains("mp3quran.net") || t.live()) {
            b+="<p>MP3Quran · https://docs.mp3quran.net/</p><p>https://www.mp3quran.net/privacy-en.html</p>";
        }
        if one.is_none() || one.is_some_and(|t| t.key.starts_with("episode-")) {
            b+="<p>Read Alfurqan · Hashem Nabil · CC BY-ND 4.0<br>https://creativecommons.org/licenses/by-nd/4.0/<br>https://feeds.simplecast.com/HL9g21kR</p>";
        }
        if let Some(t) = one {
            b += &format!("<p>{}</p>", esc(&t.url))
        }
        for x in list(&self.voices) {
            if one.is_some_and(|t| t.url != st(&x["audio_url"])) {
                continue;
            }
            b += &format!(
                "<p>{}</p><small>Nasheed Directory · {}</small>",
                esc(st(&x["attribution_text"])),
                esc(st(&x["verification_status"]))
            );
        }
        self.modal(self.t(INFO), &b)
    }
    fn click(&mut self, action: &str) {
        let mut args = action.split(':');
        let cmd = args.next().unwrap_or_default();
        let arg = args.next().unwrap_or_default();
        let i = arg.parse::<usize>().unwrap_or(0);
        let chosen = self.p.tracks.get(&self.menu).cloned();
        if popup().open() {
            popup().close()
        }
        match cmd {
 "retry"=>{if let Some(t)=self.current(){let offset=self.p.position.get(&t.key).copied().unwrap_or_default();self.start(t,offset)}},
 "nav"=>self.nav(arg),
 "theme"=>{self.p.dark = !self.p.dark;self.draw()},
 "toggle"=>self.toggle_audio(),
 "mute"=>{audio().set_muted(!audio().muted());self.deck()},
 "prev"|"next"=>self.step(cmd=="next"),
 "repeat"=>{self.repeat=(self.repeat+1)%3;self.deck();self.note(["Repeat off|دون تكرار|পুনরাবৃত্তি বন্ধ","Repeat queue|تكرار القائمة|সারি পুনরাবৃত্তি","Repeat track|تكرار المقطع|ট্র্যাক পুনরাবৃত্তি"][self.repeat as usize])},
 "settings"=>self.settings(),
 "profile"=>self.profile_card(i as u32),
 "rec"=>{self.p.rec=i as u32;self.nav("quran")},
 "rights"=>self.rights(None),
 "detail"=>self.rights(chosen.as_ref()),
 "play"|"jump"|"more"|"fav"=>{
 let Some(t)=self.shown.get(i).cloned() else{return};
 self.remember(&t);
 match cmd{
 "fav"=>{toggle(&mut self.p.fav,&t.key);self.stage()},
 "more"=>{self.menu=t.key.clone();self.options(&t)},
 _=>{
 let jump=args.next().and_then(|j|j.parse::<usize>().ok()).and_then(|j|self.p.marks.get(&t.key)?.get(j)).map(|v|*v as f64);
 if jump.is_none() && self.p.current==t.key && !audio().src().is_empty() && self.view!="offline" && self.view!="quran"{self.toggle_audio();return}
 let offset=jump.or_else(||self.p.position.get(&t.key).copied()).unwrap_or_default();
 let items=self.shown.clone();self.queue(&items);self.start(t,offset);
 if self.view=="quran"{self.nav("reader")}
 }
 }
 }
 "now"=>if let Some(t)=self.current(){if t.n>0{self.nav("reader")}else{self.menu=t.key.clone();self.options(&t)}}else{self.nav("quran")},
 "mark"=>if let Some(t)=self.current(){
 if t.live()||audio().src().is_empty(){self.nav("mark");return}
 let stamp=audio().current_time() as u32;
 let v=self.p.marks.entry(t.key).or_default();if !v.contains(&stamp){v.push(stamp);v.sort_unstable();}
 self.note(DONE);if self.view=="mark"{self.stage()}
 },
 "at"=>{if audio().duration().is_finite(){audio().set_current_time(i as f64/1000.);if audio().paused(){self.toggle_audio()}}},
 "back"|"forward"=>{self.page=if cmd=="back"{self.page.saturating_sub(1)}else{self.page+1};self.stage();el("main").set_scroll_top(0.)},
 "clear"=>{self.p.recent.clear();self.stage()},
 "enqueue"=>if let Some(t)=chosen{
 if self.p.current!=t.key{
 let q=&mut self.p.queue;q.retain(|k|k!=&t.key);
 let idx=q.iter().position(|k|*k==self.p.current).map(|j|j+1).unwrap_or_default();
 q.insert(idx,t.key);self.note(DONE);self.stage()
 }
 },
 "remove"=>{
 if self.view=="single"{if let Some(v)=self.p.lists.get_mut(&self.choice){v.retain(|k|k!=&self.menu)}}
 else {self.p.queue.retain(|k|k!=&self.menu)}
 self.stage()
 },
 "unmark"=>{self.p.marks.remove(&self.menu);self.stage()},
 "artist"=>if let Some(t)=chosen{if t.n>0{self.profile_card(t.rid)}else{self.profile=t.by;self.nav("artist")}},
 "import"=>import(if self.view=="offline"{"local".into()}else{self.view.clone()}),
 "download"=>if let Some(t)=chosen{self.note(LOAD);download(t)},
 "forget"=>if let Some(t)=chosen{self.modal(&t.label(self),&btn("confirm",self.t("Remove this device copy|حذف نسخة الجهاز|ডিভাইসের কপি মুছুন")))},
 "confirm"=>if let Some(t)=chosen{
 if let Some(path)=self.p.offline.get(&t.key).cloned(){
 if self.p.current==t.key{self.seq+=1;let _=audio().pause();let _=audio().remove_attribute("src");audio().load();self.active=false;self.loading=false}
 forget(t,path)
 }},
 "list"=>if let Some(name)=self.p.lists.keys().nth(i).cloned(){self.choice=name;self.nav("single")},
 "addlist"=>self.choose_list(),
 "put"=>if let Some(items)=self.p.lists.values_mut().nth(i){if !items.contains(&self.menu){items.push(self.menu.clone())}self.note(DONE);self.stage()},
 "new"|"newadd"=>self.modal(self.t(NAV[9].1),&format!("<div class='group'><input id='name' maxlength='70' class='box' aria-label='{}' autofocus>{}</div>",self.t(NAV[9].1),btn(if cmd=="new"{"create"}else{"createadd"},self.t("Create|إنشاء|তৈরি করুন")))),
 "create"|"createadd"=>{let name=input("name").value().trim().to_string();
 if name.is_empty()||self.p.lists.contains_key(&name){self.note("Enter a unique name|أدخل اسماً فريداً|ভিন্ন নাম দিন");return}
 self.p.lists.insert(name,if cmd=="create"{vec![]}else{vec![self.menu.clone()]});self.stage();self.note(DONE)
 },
 "refresh"=>{self.note(LOAD);spawn_local(async{catalog()})},
 _=>()
 }
        self.save();
    }
    fn change(&mut self, id: &str, v: &str) {
        match id {
            "language" => {
                self.p.lang = match v {
                    "ar" => 1,
                    "bn" => 2,
                    _ => 0,
                };
                self.online_catalog = false;
                self.draw();
                spawn_local(async { catalog() })
            }
            "speed" => {
                let rate = v.parse::<f64>().unwrap_or(1.).clamp(0.5, 2.);
                self.p.speed = Some(rate);
                audio().set_playback_rate(rate);
                self.deck()
            }
            "sleep" => {
                self.until = match v {
                    "end" => -1.,
                    "0" => 0.,
                    "running" => self.until,
                    _ => js_sys::Date::now() + v.parse::<f64>().unwrap_or(0.) * 60000.,
                };
                self.deck();
                self.tick()
            }
            "quality" => {
                self.p.quality = v.into();
                let url = st(&self.variants[v]["url"]).to_owned();
                if !url.is_empty() {
                    self.source(&url, audio().current_time())
                }
            }
            _ => (),
        }
        self.save()
    }
}
fn listen(target: &web_sys::EventTarget, event: &str, f: impl FnMut(web_sys::Event) + 'static) {
    let cb = Closure::<dyn FnMut(web_sys::Event)>::new(f);
    target
        .add_event_listener_with_callback(event, cb.as_ref().unchecked_ref())
        .unwrap();
    cb.forget();
}
#[wasm_bindgen(start)]
pub fn run() {
    console_error_panic_hook::set_once();
    app(|a| {
        if let Some(p) = window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|s| s.get_item("saut.v1").ok().flatten())
            .and_then(|s| serde_json::from_str(&s).ok())
        {
            a.p = p
        }
        a.p.lang = a.p.lang.min(2);
        audio().set_volume(a.p.vol.unwrap_or(0.75).clamp(0., 1.));
        audio().set_playback_rate(a.p.speed.unwrap_or(1.).clamp(0.5, 2.));
        a.draw()
    });
    listen(&doc(), "click", |e| {
        let Some(node) = e.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        if let Ok(Some(button)) = node.closest("[data-a]") {
            if let Some(s) = button.get_attribute("data-a") {
                app(|a| a.click(&s))
            }
        }
    });
    listen(&doc(), "input", |e| {
        let Some(i) = e
            .target()
            .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
        else {
            return;
        };
        app(|a| match i.id().as_str() {
            "find" => {
                a.query = i.value().trim().to_owned();
                a.page = 0;
                el("main").set_scroll_top(0.);
                a.stage()
            }
            "seek" => audio().set_current_time(i.value_as_number()),
            "vol" => {
                let v = i.value_as_number();
                audio().set_volume(v);
                audio().set_muted(false);
                a.p.vol = Some(v);
                a.save()
            }
            _ => (),
        })
    });
    listen(&doc(), "change", |e| {
        if let Some(s) = e
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlSelectElement>().ok())
        {
            app(|a| a.change(&s.id(), &s.value()))
        }
    });
    listen(&doc(), "keydown", |e| {
        let k = e.unchecked_into::<web_sys::KeyboardEvent>();
        if popup().open() {
            return;
        }
        if k.ctrl_key() && k.key() == "f" {
            k.prevent_default();
            input("find").select();
            return;
        }
        if k.target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .is_some_and(|n| matches!(n.tag_name().as_str(), "INPUT" | "SELECT" | "BUTTON"))
        {
            return;
        }
        match k.key().as_str() {
            " " => {
                k.prevent_default();
                app(|a| a.toggle_audio())
            }
            "ArrowRight" => seek(10.),
            "ArrowLeft" => seek(-10.),
            _ => (),
        }
    });
    let sound = audio();
    listen(&sound, "loadedmetadata", |_| {
        app(|a| {
            if a.pending > 0. && a.pending < audio().duration() && audio().duration().is_finite() {
                audio().set_current_time(a.pending)
            }
            a.pending = 0.;
        })
    });
    listen(&sound, "waiting", |_| {
        app(|a| {
            if !audio().paused() && !a.loading {
                a.loading = true;
                a.loading_since = js_sys::Date::now();
                a.deck()
            }
        })
    });
    listen(&sound, "playing", |_| {
        app(|a| {
            a.loading = false;
            a.loading_since = 0.;
            text("notice", "");
            a.active = true;
            let key = a.p.current.clone();
            a.p.recent.retain(|x| x != &key);
            a.p.recent.insert(0, key);
            a.p.recent.truncate(40);
            a.save();
            a.deck();
            a.stage()
        })
    });
    listen(&sound, "pause", |_| {
        app(|a| {
            if !audio().ended() && audio().paused() {
                a.loading = false;
                a.active = false;
                a.progress();
                a.save();
                a.deck();
                a.stage()
            }
        })
    });
    listen(&sound, "ended", |_| app(|a| a.ended()));
    listen(&sound, "error", |_| {
        app(|a| {
            a.loading = false;
            a.active = false;
            a.deck();
            a.failure()
        })
    });
    listen(&window(), "pagehide", |_| {
        app(|a| {
            a.progress();
            a.save()
        })
    });
    let timer = Closure::<dyn FnMut()>::new(|| app(|a| a.tick()));
    window()
        .set_interval_with_callback_and_timeout_and_arguments_0(timer.as_ref().unchecked_ref(), 250)
        .unwrap();
    timer.forget();
    media_keys();
    catalog();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_invariants() {
        let a = App::default();
        for names in &a.names {
            assert_eq!(names.len(), 114);
            assert!(names.iter().all(|name| !name.trim().is_empty()))
        }
        assert_eq!(a.chapters(1).len(), 114);
        for rec in list(&a.rec) {
            let id = rec["id"].as_u64().unwrap() as u32;
            let tracks = a.chapters(id);
            assert_eq!(tracks.len(), list(&rec["coverage"]["surahs"]).len());
            for t in tracks {
                assert!(
                    t.url.ends_with(&format!("{:03}.mp3", t.n)) && t.url.starts_with("https://")
                )
            }
        }
    }
    #[test]
    fn voice_and_podcast_evidence() {
        let a = App::default();
        for item in list(&a.voices) {
            assert_eq!(item["instrumentation"], "voice_only");
            for k in [
                "artist",
                "source_url",
                "license_url",
                "rights_evidence_url",
                "sha256",
                "attribution_text",
            ] {
                assert!(!st(&item[k]).is_empty())
            }
        }
        for t in a.extras() {
            assert!(t.url.starts_with("https://"));
            if t.kind == "pod" {
                assert!(t.url.starts_with("https://cdn.simplecast.com/"))
            }
        }
    }
    #[test]
    fn timed_text_respects_gaps_and_endpoints() {
        let timing = json!({"ayahs":[[0,100,200],[1,300,700],[2,700,900]]});
        for (ms, n) in [(0, -2), (100, 0), (200, -2), (699, 1), (700, 2), (900, -2)] {
            assert_eq!(active_ayah(&timing, ms as f64), n)
        }
    }
    #[test]
    fn library_round_trip() {
        let mut a = App::default();
        let items = a.chapters(1);
        a.queue(&items);
        toggle(&mut a.p.fav, &items[1].key);
        a.p.position.insert(items[1].key.clone(), 15.);
        a.p = serde_json::from_str(&serde_json::to_string(&a.p).unwrap()).unwrap();
        assert_eq!(a.resolve_keys(&a.p.queue).len(), 114);
        assert_eq!(a.resolve_keys(&a.p.fav)[0].n, 2);
        assert_eq!(a.p.position[&items[1].key], 15.);
        toggle(&mut a.p.fav, &items[1].key);
        assert!(a.p.fav.is_empty())
    }
    #[test]
    fn escapes_external_titles() {
        assert_eq!(esc("<a '&\">"), "&lt;a &#39;&amp;&quot;&gt;")
    }
}
