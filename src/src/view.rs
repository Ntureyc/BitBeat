use super::*;
pub const NAV: [(&str, &str, &str); 12] = [
    (
        "home",
        "Home|الرئيسية|হোম",
        "M3 10 12 3l9 7v11h-7v-7h-4v7H3Z",
    ),
    (
        "quran",
        "Quran|القرآن|কুরআন",
        "M12 6Q6 3 2 5v14q5-2 10 1 5-3 10-1V5q-4-2-10 1v14",
    ),
    (
        "rec",
        "Reciters|القراء|কারিগণ",
        "M9 5a3 3 0 0 1 6 0v6a3 3 0 0 1-6 0ZM5 10a7 7 0 0 0 14 0m-7 7v5m-4 0h8",
    ),
    (
        "nasheed",
        "Nasheeds|الأناشيد|নাশিদ",
        "M3 11v3m4-7v11m5-15v18m5-14v9m4-5v3",
    ),
    (
        "dua",
        "Duas & adhkar|الدعاء والأذكار|দোয়া ও যিকির",
        "M21 13a9 9 0 0 1-10-10 9 9 0 1 0 10 10Z",
    ),
    (
        "talk",
        "Lectures|الدروس|আলোচনা",
        "M3 17V11a9 9 0 0 1 18 0v6M3 13h4v7H3Zm14 0h4v7h-4Z",
    ),
    (
        "pod",
        "Podcasts|البودكاست|পডকাস্ট",
        "M9 13a4 4 0 1 1 6 0M6 16a8 8 0 1 1 12 0m-8-1h4l-1 7h-2Z",
    ),
    (
        "fav",
        "Favorites|المفضلة|পছন্দের",
        "M12 21 3 12C-2 5 7-1 12 6c5-7 14-1 9 6Z",
    ),
    ("mark", "Bookmarks|العلامات|বুকমার্ক", "M6 3h12v18l-6-5-6 5Z"),
    (
        "lists",
        "Playlists|قوائم التشغيل|প্লেলিস্ট",
        "M3 5h18M3 11h12M3 17h8m5-3 6 4-6 3Z",
    ),
    (
        "recent",
        "Recently played|استمعت مؤخراً|সম্প্রতি শোনা",
        "M3 12a9 9 0 1 0 2-6L3 9m0-5v5h5m4-2v6l4 2",
    ),
    (
        "offline",
        "Offline|دون اتصال|অফলাইন",
        "M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5",
    ),
];
pub const ADD: &str = "Import audio|استيراد صوت|অডিও যোগ করুন";
pub const PLAY: &str = "Play|تشغيل|চালান";
pub const MORE: &str = "Options|الخيارات|বিকল্প";
pub const CONT: &str = "Continue listening|متابعة الاستماع|শোনা চালিয়ে যান";
pub const QUEUE: &str = "Queue|قائمة الانتظار|সারি";
pub const SLEEP: &str = "Sleep timer|مؤقت النوم|স্লিপ টাইমার";
pub const SPEED: &str = "Playback speed|سرعة التشغيل|গতি";
pub const REMOVE: &str = "Remove|إزالة|সরান";

pub const SAVE: &str = "Save offline|حفظ دون اتصال|অফলাইনে রাখুন";
pub const EMPTY: &str = "Nothing here yet|لا توجد عناصر بعد|এখনও কিছু নেই";
pub const SETTINGS: &str = "Listening settings|إعدادات الاستماع|শোনার সেটিংস";
pub const VERSES: &str = "Ayahs|الآيات|আয়াত";
pub const INFO: &str = "Sources & rights|المصادر والحقوق|উৎস ও স্বত্ব";
pub const LOCAL: &str = "On this device|على هذا الجهاز|এই ডিভাইসে";
pub const PICK: &str = "Choose recitation|اختر التلاوة|তিলাওয়াত বাছুন";
pub const LOAD: &str = "Loading…|جار التحميل…|লোড হচ্ছে…";
pub const DONE: &str = "Saved|تم الحفظ|সংরক্ষিত";
pub const FAIL:&str="Could not load audio. Check your connection or try another recording.|تعذر تشغيل الصوت. تحقق من اتصالك أو جرب تسجيلاً آخر.|অডিও চালু হয়নি। সংযোগ পরীক্ষা করুন অথবা অন্যটি বাছুন।";
fn path(name: &str) -> &str {
    match name{
 "play"=>"M7 4v16l13-8Z","pause"=>"M6 4h4v16H6Zm8 0h4v16h-4Z",
 "prev"=>"M5 5v14M19 5 8 12l11 7Z","next"=>"M19 5v14M5 5l11 7-11 7Z",
 "more"=>"M5 12h.1M12 12h.1M19 12h.1","queue"=>"M2 5h20M2 11h18M2 17h11m4-3 5 3-5 3Z",
 "settings"=>"M3 6h5m4 0h9M3 17h10m4 0h4M8 4h4v4H8Zm5 11h4v4h-4Z",
 "repeat"=>"M4 11V6h15l-3-3m3 3-3 3m4 4v5H5l3 3m-3-3 3-3",
 "speaker"=>"M3 9h4l5-5v16l-5-5H3ZM16 8q4 4 0 8m3-11q6 7 0 14",
 "muted"=>"M3 9h4l5-5v16l-5-5H3Zm13 0 6 6m0-6-6 6",
 "close"=>"M5 5l14 14M19 5 5 19","plus"=>"M12 4v16M4 12h16",
 "theme"=>"M16 12a4 4 0 1 0-8 0 4 4 0 1 0 8 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1",
 _=>NAV.iter().find(|v|v.0==name).map(|v|v.2).unwrap_or("")}
}
fn svg(name: &str) -> String {
    format!(
        "<svg aria-hidden='true' viewBox='0 0 24 24'><path stroke-width='{}' d='{}'/></svg>",
        if name == "more" { 4.0 } else { 1.7 },
        path(name)
    )
}
pub fn btn(action: &str, title: &str) -> String {
    format!("<button data-a='{}'>{}</button>", esc(action), esc(title))
}
fn icon(action: &str, name: &str, label: &str, on: bool) -> String {
    format!(
        "<button data-a='{}' title='{}' aria-label='{}' class='icon {}'>{}</button>",
        esc(action),
        esc(label),
        esc(label),
        if on { "on" } else { "" },
        svg(name)
    )
}
pub fn select(id: &str, value: &str, opts: Vec<(String, String)>, label: &str) -> String {
    let mut s = format!("<select id='{id}' aria-label='{}'>", esc(label));
    for (k, v) in opts {
        s += &format!(
            "<option value='{}' {}>{}</option>",
            esc(&k),
            if k == value { "selected" } else { "" },
            esc(&v)
        )
    }
    s + "</select>"
}
fn wave() -> String {
    let mut s = String::from("<svg aria-hidden='true' class='wave' viewBox='0 0 480 230'>");
    for i in 0..90 {
        let x = i as f64;
        let y = 115. + (x / 9.).sin() * 14.;
        let h = 4.
            + (x / 7.).sin().abs().powi(3) * 69. * (x / 34.).sin().abs()
            + 15. * (x / 3.5).sin().abs();
        s += &format!(
            "<path opacity='{:.2}' d='M{} {:.1}v{:.1}'/>",
            (x / 48.).min(1.),
            i * 6,
            y - h,
            2. * h
        );
    }
    s + "</svg>"
}
impl App {
    pub fn style_name<'a>(&self, name: &'a str) -> &'a str {
        self.t(match name {
            "murattal" => "Murattal|مرتل|মুরাত্তাল",
            "mujawwad" => "Mujawwad|مجود|মুজাওয়াদ",
            "muallim" => "Teaching|معلم|শিক্ষামূলক",
            "archival" => "Archive|أرشيف|আর্কাইভ",
            "featured" => "Selected|مختارات|নির্বাচিত",
            _ => name,
        })
    }
    pub fn draw(&mut self) {
        let l = self.p.lang;
        let root = doc().document_element().unwrap();
        root.set_class_name(if self.p.dark { "dark" } else { "" });
        root.set_attribute("lang", lang(l)).unwrap();
        root.set_attribute("dir", if l == 1 { "rtl" } else { "ltr" })
            .unwrap();
        let mut nav = String::new();
        for (i, (id, name, _)) in NAV.iter().enumerate() {
            if i == 7 {
                nav += &format!(
                    "<small>{}</small>",
                    self.t("Your library|مكتبتك|আপনার লাইব্রেরি")
                )
            }
            nav += &format!(
                "<button class='{}' data-a='nav:{id}'>{}{}</button>",
                if self.view == *id && self.query.is_empty() {
                    "on"
                } else {
                    ""
                },
                svg(id),
                self.t(name)
            );
        }
        html("nav", &nav);
        html(
            "prefs",
            &format!(
                "<button data-a='settings'>{}{}</button>",
                svg("settings"),
                self.t(SETTINGS)
            ),
        );
        let find = self.t(
            "Search chapters, reciters and audio|ابحث عن سورة أو قارئ أو صوت|সূরা, কারি ও অডিও খুঁজুন",
        );
        input("find").set_placeholder(find);
        input("find").set_attribute("aria-label", find).unwrap();
        html(
            "tools",
            &format!(
                "{}{}{}",
                select(
                    "language",
                    lang(l),
                    vec![
                        ("en".into(), "English".into()),
                        ("ar".into(), "العربية".into()),
                        ("bn".into(), "বাংলা".into())
                    ],
                    "Language · اللغة · ভাষা"
                ),
                icon(
                    "theme",
                    "theme",
                    self.t("Switch theme|تبديل المظهر|থিম বদলান"),
                    false
                ),
                icon("nav:queue", "queue", self.t(QUEUE), self.view == "queue")
            ),
        );
        self.stage();
        self.deck();
    }
    pub fn deck(&self) {
        let cur = self.current();
        let title = cur
            .as_ref()
            .map(|t| t.label(self))
            .unwrap_or_else(|| "saut.".into());
        let by = cur
            .as_ref()
            .map(|t| t.by.as_str())
            .unwrap_or(self.t("Sound for the soul.|صوت للروح.|আত্মার জন্য ধ্বনি।"));
        html("now",&format!("<img src='mark.svg' alt=''><button data-a='now' class='clip'><b>{}</b><small id='by'>{}</small></button>",esc(&title),esc(if self.loading{self.t(LOAD)}else{by})));
        let mut transport = icon("mark", "mark", self.t(NAV[8].1), false);
        transport += &icon("prev", "prev", self.t("Previous|السابق|আগের"), false);
        transport += &format!(
            "<button class='big' data-a='toggle' aria-label='{}'>{}</button>",
            if self.active {
                self.t("Pause|إيقاف مؤقت|বিরতি")
            } else {
                self.t(PLAY)
            },
            svg(if self.active { "pause" } else { "play" })
        );
        transport += &icon("next", "next", self.t("Next|التالي|পরের"), false);
        transport += &icon(
            "repeat",
            "repeat",
            self.t("Repeat|تكرار|পুনরাবৃত্তি"),
            self.repeat != 0,
        );
        if self.repeat == 2 {
            transport += "<sup>1</sup>"
        }
        html("transport", &transport);
        html("extra",&format!("<button id='timer' data-a='settings'>{:.2}×</button>{}<input type='range' dir='ltr' aria-label='{}' id='vol' min='0' max='1' step='.01' value='{}'>{}",audio().playback_rate(),icon("mute",if audio().muted(){"muted"}else{"speaker"},self.t("Mute|كتم|নীরব"),false),self.t("Volume|الصوت|ভলিউম"),audio().volume(),icon("nav:queue","queue",self.t(QUEUE),false)));
        el("seek")
            .set_attribute("aria-label", self.t("Seek|تقديم|সময়"))
            .unwrap();
    }
    pub fn modal(&self, title: &str, body: &str) {
        html(
            "popup",
            &format!(
                "<div class='line'><h2>{}</h2>{}</div>{}",
                esc(title),
                icon("close", "close", self.t("Close|إغلاق|বন্ধ"), false),
                body
            ),
        );
        if !popup().open() {
            let _ = popup().show_modal();
        }
    }
    fn rows(&mut self, tracks: Vec<Track>) -> String {
        let mut s = String::new();
        self.shown = tracks;
        let count = self.shown.len();
        if count == 0 {
            return format!(
                "<p class='empty'>{}</p>",
                if self.query.is_empty() {
                    self.t(EMPTY)
                } else {
                    self.t("No results|لا توجد نتائج|কিছু পাওয়া যায়নি")
                }
            );
        }
        let pages = count.div_ceil(24);
        self.page = self.page.min(pages - 1);
        for (i, t) in self.shown.iter().enumerate().skip(self.page * 24).take(24) {
            let key = &t.key;
            let playing = self.p.current == *key && self.active;
            let num = if playing {
                svg("nasheed")
            } else if t.n > 0 {
                format!("{:02}", t.n)
            } else {
                svg(if t.live() { "rec" } else { "play" })
            };
            let mut by = esc(&t.by);
            if t.live() {
                by += " · ";
                by += self.t("Live|مباشر|সরাসরি")
            }
            if self.p.offline.contains_key(key) {
                by += " · ";
                by += self.t(LOCAL)
            }
            if let Some(pos) = self.p.position.get(key).filter(|p| **p > 1.) {
                by += &format!(" · {}", fmt(*pos))
            }
            s+=&format!("<div class='row'><button data-a='play:{i}' class='track {}'><i class='num'>{num}</i><span><b>{}</b><small>{by}</small></span></button>",if playing{"active"}else{""},esc(&t.label(self)));
            if t.n > 0 && self.p.lang != 1 {
                s += &format!(
                    "<span class='arabic' lang='ar' dir='rtl'>{}</span>",
                    esc(&self.names[1][t.n as usize - 1])
                )
            }
            if self.view == "mark" && self.query.is_empty() {
                for (j, pos) in self.p.marks.get(key).into_iter().flatten().enumerate() {
                    s += &btn(&format!("jump:{i}:{j}"), &fmt(*pos as f64))
                }
            }
            s += &icon(
                &format!("fav:{i}"),
                "fav",
                self.t(NAV[7].1),
                self.p.fav.contains(key),
            );
            s += &icon(&format!("more:{i}"), "more", self.t(MORE), false);
            s += "</div>";
        }
        if pages > 1 {
            s += &self.pages(pages)
        }
        s
    }
    fn pages(&self, pages: usize) -> String {
        format!(
            "<div id='pages' class='line'>{}<span>{} / {pages}</span>{}</div>",
            btn("back", self.t("Previous|السابق|আগের")),
            self.page + 1,
            btn("forward", self.t("Next|التالي|পরের"))
        )
    }

    pub fn stage(&mut self) {
        let mut s = String::new();
        let v = if self.query.is_empty() {
            self.view.clone()
        } else {
            "search".into()
        };
        let title = match v.as_str() {
            "search" => self.t("Search results|نتائج البحث|অনুসন্ধানের ফল"),
            "queue" => self.t(QUEUE),
            "artist" => &self.profile,
            "single" => &self.choice,
            "reader" => self.t(VERSES),
            _ => NAV
                .iter()
                .find(|x| x.0 == v)
                .map(|x| self.t(x.1))
                .unwrap_or_default(),
        };
        if v != "home" {
            s += &format!("<h1 class='page-title'>{}</h1>", esc(title))
        }
        let rec = self.edition(self.p.rec);
        let name = esc(st(&rec["reciter"]["name"]));
        let style = format!(
            "{} · {}",
            st(&rec["riwayahs"][0]["name"]),
            self.style_name(st(&rec["style"]))
        );
        let mut tracks = vec![];
        let mut rows = true;
        match v.as_str() {
            "home" => {
                let cont = self.current();
                let heading = cont.as_ref().map(|t| t.label(self)).unwrap_or_else(|| {
                    self.t("Sound for the soul.|صوت للروح.|আত্মার জন্য ধ্বনি।")
                        .into()
                });
                let label = if cont.is_some() {
                    self.t(CONT)
                } else {
                    self.t("Quran · Nasheeds · Spiritual audio|القرآن · الأناشيد · صوتيات إيمانية|কুরআন · নাশিদ · আধ্যাত্মিক অডিও")
                };
                let by = cont
                    .as_ref()
                    .map(|t| esc(&t.by))
                    .unwrap_or_else(|| format!("{} · {name}", esc(&self.chapter(1))));
                s+=&format!("<div class='hero'>{}<div class='label'>{label}</div><h1>{}</h1><p>{by}</p><button data-a='toggle'>{}{}</button></div>",wave(),esc(&heading),svg(if self.active{"pause"}else{"play"}),if self.active{self.t("Pause|إيقاف مؤقت|বিরতি")}else{self.t(PLAY)});
                s += &format!(
                    "<div class='line'><h2>{}</h2>{}</div>",
                    if self.p.recent.is_empty() {
                        self.t("Start listening|ابدأ الاستماع|শুনতে শুরু করুন")
                    } else {
                        self.t(NAV[10].1)
                    },
                    btn("nav:quran", self.t("All surahs|كل السور|সব সূরা"))
                );
                tracks = self.resolve_keys(&self.p.recent);
                let chapters = self.chapters(self.p.rec);
                for n in [1, 36, 55, 67, 18, 112, 113, 114] {
                    if !self.p.recent.is_empty() || tracks.len() >= 8 {
                        break;
                    }
                    if let Some(t) = chapters
                        .iter()
                        .find(|x| x.n == n && !tracks.iter().any(|y| y.key == x.key))
                    {
                        tracks.push(t.clone())
                    }
                }
                tracks.truncate(8);
            }
            "quran" => {
                s += &format!(
                    "<div class='line'><div><b>{name}</b><small>{}</small></div>{}</div>",
                    esc(&style),
                    btn("nav:rec", self.t(PICK))
                );
                tracks = self.chapters(self.p.rec);
                if tracks.len() != 114 {
                    s += &format!("<p>{} / 114</p>", tracks.len())
                }
            }
            "rec" | "search" => {
                let q = self.query.to_lowercase();
                let matches = |s: &str| q.split_whitespace().all(|w| s.to_lowercase().contains(w));
                if v == "search" {
                    tracks = self.chapters(self.p.rec);
                    if tracks.len() != 114 {
                        let have: Vec<_> = tracks.iter().map(|t| t.n).collect();
                        tracks.extend(
                            self.chapters(1)
                                .into_iter()
                                .filter(|t| !have.contains(&t.n)),
                        )
                    }
                    tracks.extend(self.extras());
                    tracks.retain(|t| {
                        matches(&format!(
                            "{} {} {} {}",
                            t.label(self),
                            t.by,
                            t.n,
                            if t.n > 0 {
                                self.names
                                    .iter()
                                    .map(|a| a[t.n as usize - 1].as_str())
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            } else {
                                String::new()
                            }
                        ))
                    });
                }
                let found: Vec<_> = list(&self.rec)
                    .iter()
                    .filter(|r| {
                        matches(&format!(
                            "{} {} {} {}",
                            r["reciter"]["name"],
                            r["reciter"]["code"],
                            r["style"],
                            r["riwayahs"][0]["name"]
                        ))
                    })
                    .collect();
                if !self.online_catalog {
                    s += &format!(
                        "<p>{} {}</p>",
                        self.t("Using bundled catalog|الفهرس المضمّن|সংরক্ষিত তালিকা"),
                        btn("refresh", self.t("Refresh|تحديث|রিফ্রেশ"))
                    )
                }
                let pages = found.len().div_ceil(24);
                if v == "rec" {
                    self.page = self.page.min(pages.saturating_sub(1))
                }
                if !found.is_empty() {
                    s += &format!("<h2>{} · {}</h2>", self.t(NAV[2].1), found.len());
                }
                for r in found
                    .iter()
                    .skip(if v == "rec" { self.page * 24 } else { 0 })
                    .take(if v == "rec" { 24 } else { 6 })
                {
                    let id = r["id"].as_u64().unwrap_or(0);
                    s+=&format!("<div class='row'><button class='track' data-a='rec:{id}'>{}<span><b>{}</b><small>{} · {} · {} / 114</small></span></button>{}</div>",svg("rec"),esc(st(&r["reciter"]["name"])),esc(st(&r["riwayahs"][0]["name"])),esc(self.style_name(st(&r["style"]))),list(&r["coverage"]["surahs"]).len(),icon(&format!("profile:{id}"),"more",self.t(MORE),false));
                }
                if v == "rec" {
                    rows = false;
                    if pages > 1 {
                        s += &self.pages(pages)
                    }
                } else if !tracks.is_empty() {
                    s += &format!("<h2>{}</h2>", self.t("Audio|صوتيات|অডিও"))
                } else if !found.is_empty() {
                    rows = false
                }
            }
            "nasheed" | "talk" | "dua" | "pod" => {
                if v == "pod" {
                    s+=&format!("<p>{}</p>",self.t("Add episodes you have permission to keep on this device.|أضف حلقات مسموحًا بحفظها على هذا الجهاز.|আপনার ডিভাইসে রাখার অনুমতি আছে এমন পর্ব যোগ করুন।"))
                }
                s += &format!(
                    "<div class='group'>{}{}</div>",
                    btn("import", self.t(ADD)),
                    btn("rights", self.t(INFO))
                );
                tracks = self.extras().into_iter().filter(|t| t.kind == v).collect();
            }
            "fav" => tracks = self.resolve_keys(&self.p.fav),
            "artist" => {
                tracks = self
                    .extras()
                    .into_iter()
                    .filter(|t| t.by == self.profile)
                    .collect()
            }
            "queue" => tracks = self.resolve_keys(&self.p.queue),
            "offline" => {
                s += &btn("import", self.t(ADD));
                tracks = self.resolve_keys(&self.p.offline.keys().cloned().collect::<Vec<_>>())
            }
            "recent" => {
                s += &btn("clear", self.t("Clear history|مسح السجل|ইতিহাস মুছুন"));
                tracks = self.resolve_keys(&self.p.recent)
            }
            "mark" => tracks = self.resolve_keys(&self.p.marks.keys().cloned().collect::<Vec<_>>()),
            "lists" => {
                rows = false;
                s += &btn("new", self.t("New playlist|قائمة جديدة|নতুন প্লেলিস্ট"));
                for (i, (k, items)) in self.p.lists.iter().enumerate() {
                    s += &format!(
                        "<div class='row'>{} {} · {}</div>",
                        svg("lists"),
                        btn(&format!("list:{i}"), k),
                        items.len()
                    )
                }
            }
            "single" => {
                s += &btn("nav:lists", self.t(NAV[9].1));
                if let Some(keys) = self.p.lists.get(&self.choice) {
                    tracks = self.resolve_keys(keys)
                }
            }
            "reader" => {
                rows = false;
                if let Some(t) = self.current() {
                    s += &format!(
                        "<div class='line'><h2>{}</h2>{}</div><p>{}</p>",
                        esc(&t.label(self)),
                        btn("nav:quran", self.t(NAV[1].1)),
                        esc(&t.by)
                    );
                    let ayahs = list(&self.timing["ayahs"]);
                    if ayahs.is_empty() {
                        s += &format!(
                            "<p class='empty'>{}</p>",
                            if self.waiting_text {
                                self.t(LOAD)
                            } else {
                                self.t("No verse timing available for this recording.|لا يتوفر توقيت آيات لهذا التسجيل.|এই রেকর্ডিংয়ে আয়াতের সময় নেই।")
                            }
                        )
                    }
                    for a in ayahs {
                        let no = a[0].as_i64().unwrap_or(0);
                        if self.timing["untimed"] == true {
                            s += &format!(
                                "<p class='verse' dir='rtl' lang='ar'>{} <small>{no}</small></p>",
                                esc(st(&a[3]))
                            );
                            continue;
                        }
                        s+=&format!("<button class='verse {}' id='ayah{no}' data-a='at:{}' lang='ar' dir='rtl'>{} <small>{}</small></button>",if self.verse==no{"active"}else{""},a[1].as_u64().unwrap_or_default(),esc(st(&a[3])),if no>0{no.to_string()}else{fmt(a[1].as_f64().unwrap_or_default()/1000.)})
                    }
                }
            }
            _ => {}
        }
        if rows {
            s += &self.rows(tracks)
        }
        html("stage", &s);
    }
    pub fn options(&self, t: &Track) {
        let mut b = String::from("<div class='group'>");
        for (a, title) in [
            ("enqueue", "Play next|تشغيل تالياً|এরপর চালান"),
            (
                "addlist",
                "Add to playlist|إضافة إلى قائمة|প্লেলিস্টে যোগ করুন",
            ),
            ("artist", "Profile|الملف الشخصي|পরিচিতি"),
            ("detail", INFO),
        ] {
            b += &btn(a, self.t(title))
        }
        if self.p.offline.contains_key(&t.key) {
            b += &btn(
                "forget",
                self.t("Remove offline copy|حذف النسخة المحفوظة|অফলাইন কপি মুছুন"),
            )
        } else if !t.live() && !t.key.starts_with("episode-") && !t.key.starts_with("local-") {
            b += &btn("download", self.t(SAVE))
        }
        if self.view == "queue" || self.view == "single" {
            b += &btn("remove", self.t(REMOVE))
        }
        if self.view == "mark" {
            b += &btn(
                "unmark",
                self.t("Clear track bookmarks|حذف علامات التسجيل|ট্র্যাকের বুকমার্ক মুছুন"),
            )
        }
        self.modal(&t.label(self), &(b + "</div>"));
    }
    pub fn settings(&self) {
        let mut body = String::new();
        let settings = [
            (
                "speed",
                SPEED,
                audio().playback_rate().to_string(),
                vec!["0.5", "0.75", "1", "1.25", "1.5", "1.75", "2"],
            ),
            (
                "sleep",
                SLEEP,
                if self.until < 0. {
                    "end"
                } else if self.until > 0. {
                    "running"
                } else {
                    "0"
                }
                .into(),
                vec!["0", "end", "15", "30", "45", "60"],
            ),
        ];
        for (id, title, current, values) in settings {
            let mut opts = values
                .into_iter()
                .map(|k| {
                    (
                        k.into(),
                        match k {
                            "0" => self.t("Off|إيقاف|বন্ধ").to_string(),
                            "end" => self.t("End of track|نهاية المقطع|ট্র্যাক শেষে").to_string(),
                            _ => format!(
                                "{} {}",
                                k,
                                if id == "speed" {
                                    "×"
                                } else {
                                    self.t("min|دقيقة|মিনিট")
                                }
                            ),
                        },
                    )
                })
                .collect::<Vec<_>>();
            if current == "running" {
                opts.push((
                    current.clone(),
                    fmt((self.until - js_sys::Date::now()) / 1000.),
                ))
            }
            body += &format!(
                "<div class='line'><span>{}</span>{}</div>",
                self.t(title),
                select(id, &current, opts, self.t(title))
            );
        }
        let quality = self.t("Audio quality|جودة الصوت|অডিওর মান");
        let opts = self
            .variants
            .as_object()
            .map(|m| {
                m.keys()
                    .map(|k| {
                        (
                            k.clone(),
                            if k == "original" {
                                self.t("Original|الأصلية|মূল").to_string()
                            } else {
                                k.clone()
                            },
                        )
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if !opts.is_empty() {
            body += &format!(
                "<div class='line'>{} {}</div>",
                quality,
                select("quality", &self.p.quality, opts, quality)
            )
        }
        body+=&format!("<p>{}</p>",self.t("Space · play / pause   ← → · 10 s|المسافة · تشغيل وإيقاف   ← → · ١٠ ثوان|স্পেস · চালান বা থামান   ← → · ১০ সেকেন্ড"));
        body += &btn("rights", self.t(INFO));
        self.modal(self.t(SETTINGS), &body);
    }
}
