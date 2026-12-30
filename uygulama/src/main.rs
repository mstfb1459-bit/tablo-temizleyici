#![windows_subsystem = "windows"]
//! Tablo Temizleyici: çift satırları, fazla boşlukları, bozuk tarih ve sayıları yerinde gösterir, tek tıkla temizler.

mod kir;

use corseus_ortak::{
    depo::{bitti, guvenli_yaz, Depo, Is},
    dil::iki,
    dosya::{self, Neyi},
    egui::{self, pos2, vec2, Align, Align2, Color32, Id, Layout, Mesh, Rect, Rounding, ScrollArea, Sense, Shape, Stroke, Ui, UiBuilder, WidgetInfo, WidgetType},
    ikif,
    kabuk::{self, sayi, Bilgi, Kabuk, Uygulama},
    tablo::{self, Csv, Huc, Sayfa},
    tema::{self, ikon, ince, kalin, yazi, Tur},
    ton,
};
use kir::*;
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc, time::SystemTime};

static BILGI: Bilgi = Bilgi {
    kimlik: "TabloTemizleyici",
    ad: ("Tablo Temizleyici", "Table Cleaner"),
    surum: env!("CARGO_PKG_VERSION"),
    simge: include_bytes!(concat!(env!("OUT_DIR"), "/simge64.rgba")),
    takim: [0xE6F5F3, 0xD6ECE8, 0xFFFFFF, 0xF1F9F8, 0xC0DDD8, 0x12332F, 0x4C6B67, 0x0F8A7A, 0x0B6B5F, 0x4FC3B2, 0x12332F],
    boy: [1080.0, 690.0],
    en_az: [840.0, 560.0],
    tepsili: false,
    yazilar: &[],
};
/// Yapışkan kâğıtların ve tablodaki işaretlerin rengi, kir sırasıyla.
const KAGIT: [u32; TUR] = [0xFFCFCB, 0xFFE08A, 0xB9D6FF, 0xD9C8F7, 0xD5DEE0, 0xD5DEE0, 0xFFD3A8];
const SIRA: [usize; TUR] = [CIFT, BOSLUK, TARIH, SAYI, SATIR, SUTUN, HARF];
const MUREKKEP: Color32 = Color32::from_rgb(0x12, 0x33, 0x2F);
const SATIR_BOY: f32 = 29.0;
const BASLIK: f32 = 38.0;
const SAG: f32 = 226.0;

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct Veri {
    /// Kapatılmış temizlikler; büyük harf düzeltme baştan kapalıdır.
    kapali: Vec<usize>,
    harf: bool,
}
struct Dosya {
    yol: PathBuf,
    sayfalar: Vec<Arc<Vec<Vec<Huc>>>>,
    adlar: Vec<String>,
    csv: Option<Csv>,
    zaman: Option<SystemTime>,
}
struct Program {
    d: Depo<Veri>,
    f: Option<Dosya>,
    sayfa: usize,
    /// Verinin başladığı satır; bir öncesi başlıktır.
    ilk: usize,
    ayar: Ayar,
    b: Arc<Bulgu>,
    hazir: bool,
    kirli: bool,
    bak: Option<Is<Bulgu>>,
    oku: Option<Is<Result<Dosya, String>>>,
    sil: Option<Is<(Vec<Vec<Huc>>, usize)>>,
    /// Temizlenmiş tablo ve başlık yeri.
    temiz: Option<(Arc<Vec<Vec<Huc>>>, usize)>,
    kaydedildi: bool,
    sec: Option<Is<Vec<PathBuf>>>,
    yer: Option<Is<Option<PathBuf>>>,
    yaz: Option<Is<Result<PathBuf, String>>>,
    cikti: Option<PathBuf>,
    git: Option<usize>,
    /// Her tür için son gidilen satır.
    son: [u32; TUR],
    onde: bool,
}

fn main() {
    kabuk::calistir(&BILGI, |k| {
        let d: Depo<Veri> = Depo::ac(k.veri.join("secim.json"));
        let mut p = Program { d, f: None, sayfa: 0, ilk: 0, ayar: Ayar::default(), b: Arc::default(), hazir: false, kirli: false, bak: None, oku: None, sil: None, temiz: None, kaydedildi: false, sec: None, yer: None, yaz: None, cikti: None, git: None, son: [0; TUR], onde: true };
        p.secim();
        p
    });
}
fn zaman(y: &std::path::Path) -> Option<SystemTime> {
    y.metadata().ok()?.modified().ok()
}
fn kisalt(p: &egui::Painter, m: &str, f: egui::FontId, c: Color32, en: f32) -> Arc<egui::Galley> {
    let mut j = egui::text::LayoutJob::simple_singleline(m.into(), f, c);
    j.wrap = egui::text::TextWrapping::truncate_at_width(en);
    p.layout_job(j)
}
fn dolu(l: &[Vec<Huc>]) -> bool {
    l.iter().any(|r| r.iter().any(|h| !h.bos()))
}

impl Program {
    fn secim(&mut self) {
        let v = &self.d;
        let ac = std::array::from_fn(|i| if i == HARF { v.harf } else { !v.kapali.contains(&i) });
        self.ayar = Ayar { ac, ..Default::default() };
        self.son = [0; TUR];
    }
    fn tablo(&self) -> Option<Arc<Vec<Vec<Huc>>>> {
        self.f.as_ref()?.sayfalar.get(self.sayfa).cloned()
    }
    fn ac(&mut self, k: &mut Kabuk, y: PathBuf) {
        let ad = dosya::ad(&y);
        self.oku = Some(Is::basla(&k.ctx, move |_| {
            let zaman = zaman(&y);
            // CSV olduğu gibi okunur; sayı ve tarih yazımı da denetlenecek.
            let (l, csv) = tablo::oku(&y, false).map_err(|e| format!("{ad} {e}."))?;
            let l: Vec<Sayfa> = l.into_iter().filter(|s| dolu(&s.satirlar)).collect();
            if l.is_empty() {
                return Err(ikif!("{ad} boş.", "{ad} is empty."));
            }
            let adlar = l.iter().map(|s| s.ad.clone()).collect();
            Ok(Dosya { yol: y, adlar, sayfalar: l.into_iter().map(|s| Arc::new(s.satirlar)).collect(), csv, zaman })
        }));
    }
    fn gec(&mut self, sayfa: usize) {
        self.sayfa = sayfa;
        self.secim();
        self.ilk = self.tablo().and_then(|t| baslik_bul(&t)).map_or(0, |b| b + 1);
        self.temiz = None;
        self.kaydedildi = false;
        self.hazir = false;
        self.kirli = true;
        self.git = Some(0);
    }
    fn kapat(&mut self) {
        self.f = None;
        self.temiz = None;
        self.hazir = false;
    }
    fn temizle(&mut self, k: &Kabuk) {
        let Some(t) = self.tablo() else { return };
        let (b, a, ilk) = (self.b.clone(), self.ayar.clone(), self.ilk);
        self.sil = Some(Is::basla(&k.ctx, move |_| (temizle(&t, &b, &a), ilk)));
    }
    fn kaydet(&mut self, k: &Kabuk, y: PathBuf) {
        let (Some((t, ilk)), Some(f)) = (self.temiz.clone(), &self.f) else { return };
        let (ad, c) = (f.adlar[self.sayfa].clone(), f.csv.unwrap_or(Csv { ayrac: if corseus_ortak::dil::ingilizce() { ',' } else { ';' } }));
        self.yaz = Some(Is::basla(&k.ctx, move |p| {
            let b = if dosya::uzanti(&y) == "xlsx" { tablo::xlsx(&ad, &t, ilk == 1, &|| p.durdu())? } else { tablo::csv(&t, c).into_bytes() };
            guvenli_yaz(&y, &b).map_err(|_| ikif!("{} yazılamadı. Excel'de açıksa kapatıp yeniden dene.", "Couldn't write {}. If it is open in Excel, close it and try again.", dosya::ad(&y)))?;
            Ok(y)
        }));
    }
    fn ad(t: usize, n: usize) -> &'static str {
        let tek = n == 1;
        match t {
            CIFT => iki("çift satır", if tek { "duplicate row" } else { "duplicate rows" }),
            BOSLUK => iki("fazla boşluk", if tek { "cell with extra spaces" } else { "cells with extra spaces" }),
            TARIH => iki("bozuk tarih", if tek { "messy date" } else { "messy dates" }),
            SAYI => iki("bozuk sayı", if tek { "messy number" } else { "messy numbers" }),
            SATIR => iki("boş satır", if tek { "empty row" } else { "empty rows" }),
            SUTUN => iki("boş sütun", if tek { "empty column" } else { "empty columns" }),
            _ => iki("büyük küçük harf", if tek { "name in odd case" } else { "names in odd case" }),
        }
    }
    fn aciklama(&self, t: usize) -> String {
        let ornek = || self.b.huc.iter().filter(|(_, x)| x.0 >> t & 1 == 1).min_by_key(|(k, _)| **k).map(|(_, x)| x.1.metin().replace('\n', " "));
        if !self.ayar.ac[t] {
            return iki("dokunma", "leave as is").into();
        }
        match t {
            CIFT => match self.ayar.cift {
                Some(c) => {
                    let ad = self.sutun_adi(c);
                    ikif!("{ad} aynıysa biri kalır", "one kept per {ad}")
                }
                None => iki("bir tanesi kalır", "one copy is kept").into(),
            },
            BOSLUK => iki("kırpılır", "will be trimmed").into(),
            SATIR | SUTUN => iki("silinir", "will be removed").into(),
            _ => ornek().map(|o| ikif!("{o} gibi olur", "written like {o}")).unwrap_or_default(),
        }
    }
    fn sutun_adi(&self, j: usize) -> String {
        self.tablo()
            .filter(|_| self.ilk > 0)
            .and_then(|t| t[self.ilk - 1].get(j).map(|h| h.metin().split_whitespace().collect::<Vec<_>>().join(" ")))
            .filter(|m| !m.is_empty())
            .unwrap_or_else(|| ikif!("Sütun {}", "Column {}", j + 1))
    }

    fn kagitlar(&mut self, ui: &mut Ui, r: Rect) {
        let b = self.b.clone();
        let l: Vec<usize> = SIRA.into_iter().filter(|t| b.say[*t] > 0).collect();
        let boy = ((r.height() + 8.0) / l.len().max(1) as f32 - 8.0).min(62.0);
        for (s, t) in l.into_iter().enumerate() {
            let q = Rect::from_min_size(r.min + vec2(0.0, s as f32 * (boy + 8.0)), vec2(r.width(), boy));
            let c = ui.interact(q, Id::new(("kagit", t)), Sense::click());
            let ac = self.ayar.ac[t];
            let p = ui.painter();
            let z = ton::renk(KAGIT[t]);
            let y = if ac { MUREKKEP } else { ton::sonuk() };
            if ac {
                p.rect_filled(q.translate(vec2(0.0, 2.0)), 9.0, Color32::from_black_alpha(16));
                p.rect_filled(q, 9.0, if c.hovered() { ton::karistir(z, Color32::WHITE, 0.25) } else { z });
            } else {
                p.rect_stroke(q.shrink(0.5), 9.0, Stroke::new(1.0_f32, ton::kenar()));
            }
            let g = p.layout_no_wrap(sayi(b.say[t] as f64, 0), kalin(21.0), y);
            let taban = q.center().y - 11.0;
            p.galley(pos2(q.left() + 13.0, taban - g.size().y / 2.0), g.clone(), y);
            let a = kisalt(p, Self::ad(t, b.say[t]), yazi(14.5), y, q.width() - 62.0 - g.size().x);
            p.galley(pos2(q.left() + 19.0 + g.size().x, taban - a.size().y / 2.0 + 2.0), a, y);
            let a = kisalt(p, &self.aciklama(t), yazi(12.5), y.gamma_multiply(0.85), q.width() - 54.0);
            p.galley(pos2(q.left() + 14.0, q.center().y + 5.0), a, y);
            let ad = Self::ad(t, b.say[t]);
            c.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, ac, ad));
            if t != SUTUN {
                let x = Rect::from_center_size(pos2(q.right() - 21.0, q.center().y), vec2(30.0, 34.0));
                let cx = ui.interact(x, c.id.with("git"), Sense::click()).on_hover_text(iki("Sıradakini göster", "Show the next one"));
                let p = ui.painter();
                if cx.hovered() {
                    p.rect_filled(x, 7.0, y.gamma_multiply(0.13));
                }
                p.text(x.center(), Align2::CENTER_CENTER, "\u{E74B}", tema::simge_yazi(13.0), y);
                cx.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ikif!("Sıradaki {ad}", "Next: {ad}")));
                if cx.clicked() {
                    let s = self.siradaki(t);
                    self.son[t] = s;
                    self.git = Some((s as usize).saturating_sub(self.ilk));
                    continue;
                }
            }
            if c.on_hover_text(if ac { iki("Buna dokunmasın istersen tıkla", "Click to leave these alone") } else { iki("Temizlensin istersen tıkla", "Click to clean these too") }).clicked() {
                self.ayar.ac[t] = !ac;
                let ac = self.ayar.ac;
                let v = self.d.yaz();
                v.kapali = (0..TUR).filter(|i| *i != HARF && !ac[*i]).collect();
                v.harf = ac[HARF];
                self.kirli = true;
            }
        }
    }
    /// Bu türden, son gidilenden sonraki satır; bitince başa döner.
    fn siradaki(&self, t: usize) -> u32 {
        let l = || self.b.satir.iter().filter(move |x| *x.1 == t).map(|x| *x.0).chain(self.b.huc.iter().filter(move |x| x.1 .0 >> t & 1 == 1).map(|x| x.0 .0));
        l().filter(|i| *i > self.son[t]).min().or_else(|| l().min()).unwrap_or(0)
    }

    fn tablo_ciz(&mut self, ui: &mut Ui, r: Rect) {
        let temiz = self.temiz.clone();
        let Some(ham) = self.tablo() else { return };
        let (t, ilk) = temiz.clone().unwrap_or((ham, self.ilk));
        let b = if temiz.is_some() { Arc::default() } else { self.b.clone() };
        let ilk = ilk.min(t.len());
        let n = t.len() - ilk;
        let m = t.iter().skip(ilk.saturating_sub(1)).take(3000).map(Vec::len).max().unwrap_or(0);
        let bas = |j: usize| if temiz.is_some() { if ilk > 0 { t[ilk - 1].get(j).map(|h| h.metin().replace(['\n', '\r'], " ")).unwrap_or_default() } else { String::new() } } else { self.sutun_adi(j) };
        let adlar: Vec<String> = (0..m).map(bas).collect();
        let bas = |j: usize| adlar[j].clone();
        let enler: Vec<f32> = (0..m)
            .map(|j| {
                let uz = t[ilk..].iter().take(70).filter_map(|r| r.get(j)).map(|h| h.metin().chars().count()).max().unwrap_or(0);
                (uz as f32 * 7.8 + 14.0).max(bas(j).chars().count() as f32 * 8.6 + 30.0).clamp(56.0, 300.0) + 16.0
            })
            .collect();
        let sol = 52.0;
        let en: f32 = enler.iter().sum::<f32>() + sol;
        let p = ui.painter().clone();
        for i in 1..5 {
            p.rect_filled(r.expand(i as f32 * 1.5).translate(vec2(0.0, 2.0)), 10.0, Color32::from_black_alpha(6));
        }
        p.rect_filled(r, 9.0, ton::kart());
        let harita = 12.0;
        let govde = Rect::from_min_max(r.min + vec2(0.0, BASLIK), r.max - vec2(if temiz.is_some() { 0.0 } else { harita }, 0.0));
        let mut kx = 0.0;
        let mut gor = (0.0, 0.0);
        let mut degis: Option<(u32, u32)> = None;
        ui.allocate_new_ui(UiBuilder::new().max_rect(govde), |ui| {
            ui.visuals_mut().clip_rect_margin = 0.0;
            let mut a = ScrollArea::both().id_salt(("tablo", temiz.is_some())).auto_shrink(false);
            if let Some(g) = self.git.take() {
                a = a.vertical_scroll_offset((g as f32 * SATIR_BOY - govde.height() * 0.35).max(0.0));
            }
            let o = a.show_viewport(ui, |ui, vp| {
                ui.set_min_size(vec2(en, n as f32 * SATIR_BOY));
                let k = ui.clip_rect().min;
                let (i0, i1) = ((vp.top() / SATIR_BOY) as usize, ((vp.bottom() / SATIR_BOY).ceil() as usize).min(n));
                for i in i0..i1 {
                    let si = (i + ilk) as u32;
                    let y = k.y + (i as f64 * SATIR_BOY as f64 - vp.top() as f64) as f32;
                    let sr = Rect::from_min_size(pos2(k.x, y), vec2(vp.width(), SATIR_BOY));
                    let tur = b.satir.get(&si).copied();
                    let siliniyor = tur.is_some_and(|t| self.ayar.ac[t]);
                    let p = ui.painter();
                    let mut yz = ton::yazi();
                    if let Some(t) = tur {
                        let z = ton::renk(KAGIT[t]);
                        p.rect_filled(sr, 0.0, ton::karistir(ton::kart(), z, if siliniyor { 0.6 } else { 0.22 }));
                        if siliniyor {
                            yz = ton::okunur(Color32::from_rgb(0xA6, 0x5A, 0x55), ton::karistir(ton::kart(), z, 0.6), 4.5);
                        }
                    }
                    p.hline(sr.x_range(), y + SATIR_BOY, Stroke::new(1.0_f32, ton::kenar().gamma_multiply(0.5)));
                    p.text(pos2(k.x + 40.0 - vp.left(), sr.center().y), Align2::RIGHT_CENTER, if temiz.is_some() { i + 1 } else { si as usize + 1 }, ince(11.5), ton::sonuk());
                    // Satırın tamamı tıklanır: "bunu bırak" ya da geri al.
                    let birak = temiz.is_none() && self.ayar.birak.contains(&(si, TUM));
                    if tur.is_some() || birak {
                        let c = ui.interact(sr, Id::new(("satir", si)), Sense::click());
                        let ip = if birak { iki("Bu satır kalacak. Yine de silinsin istersen tıkla.", "This row stays. Click to remove it after all.") } else { iki("Bu satır kalsın istersen tıkla", "Click to keep this row") };
                        c.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ikif!("Satır {}", "Row {}", si + 1)));
                        if birak {
                            ui.painter().text(pos2(k.x + 9.0, sr.center().y), Align2::CENTER_CENTER, "\u{E73E}", tema::simge_yazi(9.0), ton::bakir());
                        }
                        if c.on_hover_text(ip).clicked() {
                            degis = Some((si, TUM));
                        }
                    }
                    let mut x = k.x + sol - vp.left();
                    for (j, e) in enler.iter().enumerate() {
                        let hr = Rect::from_min_size(pos2(x, y), vec2(*e, SATIR_BOY));
                        x += e;
                        if hr.right() < k.x || hr.left() > k.x + vp.width() {
                            continue;
                        }
                        let Some(h) = t[si as usize].get(j) else { continue };
                        let kir = b.huc.get(&(si, j as u32)).filter(|_| !siliniyor);
                        let birak = temiz.is_none() && self.ayar.birak.contains(&(si, j as u32));
                        let m = h.metin();
                        if m.is_empty() {
                            continue;
                        }
                        let mut m = m.replace(['\n', '\r'], " ");
                        if kir.is_some_and(|k| k.0 >> BOSLUK & 1 == 1) {
                            // Baştaki, sondaki ve ardışık boşluk nokta nokta görünür.
                            m = boslugu_goster(&m);
                        }
                        let sag = matches!(h, Huc::Sayi(_));
                        let p = ui.painter();
                        // Rengi, açık olan ilk temizlikten gelir.
                        let renk = kir.and_then(|k| [TARIH, SAYI, HARF, BOSLUK].into_iter().filter(|t| k.0 >> t & 1 == 1).max_by_key(|t| self.ayar.ac[*t]).map(|t| (KAGIT[t], self.ayar.ac[t])));
                        let yz = if renk.is_some_and(|r| r.1) { MUREKKEP } else { yz };
                        let g = kisalt(p, &m, yazi(14.0), yz, e - 22.0);
                        let gx = if sag { hr.right() - 20.0 - g.size().x } else { hr.left() + 4.0 };
                        let gr = Rect::from_min_size(pos2(gx, y + (SATIR_BOY - g.size().y) / 2.0), g.size());
                        if let Some((z, ac)) = renk {
                            let q = gr.expand2(vec2(7.0, 1.5));
                            if ac {
                                p.rect_filled(q, 6.0, ton::renk(z));
                            } else {
                                p.rect_stroke(q, 6.0, Stroke::new(1.0_f32, ton::karistir(ton::renk(z), ton::yazi(), 0.25)));
                            }
                        }
                        p.galley(gr.min, g, yz);
                        if siliniyor {
                            p.hline(gr.x_range(), gr.center().y + 1.0, Stroke::new(1.2_f32, yz));
                        }
                        if kir.is_some() || birak {
                            let c = ui.interact(gr.expand2(vec2(7.0, 1.5)).intersect(ui.clip_rect()), Id::new(("huc", si, j)), Sense::click());
                            let sonra = kir.map(|k| k.1.metin().into_owned()).unwrap_or_default();
                            c.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ikif!("Hücre {}:{}", "Cell {}:{}", si + 1, j + 1)));
                            if birak {
                                ui.painter().rect_stroke(gr.expand2(vec2(7.0, 1.5)), 6.0, Stroke::new(1.0_f32, ton::kenar()));
                            }
                            let ip = if birak { iki("Bu hücreye dokunulmayacak. Düzelsin istersen tıkla.", "This cell is left alone. Click to clean it after all.").to_string() } else { ikif!("Şöyle olur: {sonra}\nKalsın istersen tıkla", "Becomes: {sonra}\nClick to leave it alone") };
                            if c.on_hover_text(ip).clicked() {
                                degis = Some((si, j as u32));
                            }
                        }
                    }
                }
            });
            kx = o.state.offset.x;
            gor = (o.state.offset.y / o.content_size.y.max(1.0), (o.state.offset.y + o.inner_rect.height()) / o.content_size.y.max(1.0));
        });
        // Başlık
        let br = Rect::from_min_size(r.min, vec2(r.width(), BASLIK));
        let (zemin, by) = (ton::koyu(), ton::ustunde(ton::koyu()));
        p.rect_filled(br, Rounding { nw: 9.0, ne: 9.0, ..Default::default() }, zemin);
        let bp = p.with_clip_rect(br.with_min_x(br.left() + sol - 8.0));
        let mut x = br.left() + sol - kx;
        let mut ayar = None;
        for (j, e) in enler.iter().enumerate() {
            let q = Rect::from_min_size(pos2(x - 6.0, br.top() + 4.0), vec2(e - 2.0, BASLIK - 8.0));
            x += e;
            let gr = q.intersect(bp.clip_rect());
            if gr.width() < 4.0 {
                continue;
            }
            let bos = b.sutun.binary_search(&j).is_ok();
            let ad = if bos { iki("boş", "empty").into() } else { bas(j) };
            let f = if bos { yazi(13.5) } else { kalin(14.0) };
            if temiz.is_some() || bos {
                bp.galley(pos2(q.left() + 10.0, q.center().y - 9.0), kisalt(&bp, &ad, f, by, e - 14.0), by);
                continue;
            }
            let c = ui.interact(gr, Id::new(("bas", j)), Sense::click());
            if c.hovered() {
                bp.rect_filled(q, 6.0, by.gamma_multiply(0.14));
            }
            bp.galley(pos2(q.left() + 10.0, q.center().y - 9.0), kisalt(&bp, &ad, f, by, e - 34.0), by);
            let secili = self.ayar.cift == Some(j);
            bp.text(pos2(q.right() - 12.0, q.center().y), Align2::CENTER_CENTER, if secili { "\u{E8C8}" } else { "\u{E70D}" }, tema::simge_yazi(if secili { 12.0 } else { 9.0 }), by);
            c.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ikif!("Sütun: {ad}", "Column: {ad}")));
            let id = c.id.with("menu");
            if c.clicked() {
                ui.memory_mut(|m| m.toggle_popup(id));
            }
            egui::popup_below_widget(ui, id, &c, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                ui.set_width(306.0);
                if tema::menu_satiri(ui, "\u{E8C8}", iki("Bu sütunu aynı olanlar çift sayılsın", "Rows with the same value are duplicates"), secili).clicked() {
                    ayar = Some((j, 0));
                }
                if let Some(ay) = b.tarih.get(&j) {
                    if tema::menu_satiri(ui, "\u{E787}", iki("Önce gün yazılmış (3/1 = 3 Ocak)", "Day comes first (3/1 = 3 January)"), !ay).clicked() {
                        ayar = Some((j, 1));
                    }
                    if tema::menu_satiri(ui, "\u{E787}", iki("Önce ay yazılmış (3/1 = 1 Mart)", "Month comes first (3/1 = 1 March)"), *ay).clicked() {
                        ayar = Some((j, 2));
                    }
                }
            });
        }
        match ayar {
            Some((j, 0)) => self.ayar.cift = if self.ayar.cift == Some(j) { None } else { Some(j) },
            Some((j, a)) => {
                self.ayar.ay_once.insert(j, a == 2);
            }
            None => {}
        }
        if let Some(d) = degis {
            if !self.ayar.birak.remove(&d) {
                self.ayar.birak.insert(d);
            }
        }
        self.kirli |= ayar.is_some() || degis.is_some();
        // Kirlerin haritası: hepsi tek bakışta, tıklayınca oraya gider.
        if temiz.is_none() && n > 0 {
            let h = Rect::from_min_max(pos2(r.right() - harita, r.top() + BASLIK), r.max);
            let c = ui.interact(h, Id::new("harita"), Sense::click_and_drag());
            p.rect_filled(h, Rounding { se: 9.0, ..Default::default() }, ton::kart2());
            let dilim = (h.height() / 3.0) as usize;
            let mut var = vec![TUR; dilim];
            for (i, t) in b.satir.iter().map(|(i, t)| (*i, *t)).chain(b.huc.iter().filter_map(|((i, _), x)| [TARIH, SAYI, HARF, BOSLUK].into_iter().find(|t| x.0 >> t & 1 == 1 && self.ayar.ac[*t]).map(|t| (*i, t)))) {
                if self.ayar.ac[t] {
                    let y = ((i as usize - ilk) * dilim / n).min(dilim - 1);
                    var[y] = var[y].min(t);
                }
            }
            let mut m = Mesh::default();
            for (i, t) in var.iter().enumerate().filter(|x| *x.1 < TUR) {
                m.add_colored_rect(Rect::from_min_size(h.min + vec2(3.0, i as f32 * 3.0), vec2(7.0, 2.4)), ton::karistir(ton::renk(KAGIT[*t]), MUREKKEP, 0.22));
            }
            p.add(Shape::mesh(m));
            if gor.1 - gor.0 < 1.0 {
                let g = Rect::from_min_max(pos2(h.left() + 0.5, h.top() + h.height() * gor.0), pos2(h.right() - 0.5, h.top() + (h.height() * gor.1).max(h.height() * gor.0 + 8.0).min(h.height())));
                p.rect_stroke(g, 3.0, Stroke::new(1.0_f32, ton::sonuk()));
            }
            if let Some(q) = c.interact_pointer_pos() {
                self.git = Some((((q.y - h.top()) / h.height()).clamp(0.0, 1.0) * n as f32) as usize);
            }
        }
    }

    fn sag(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) {
        let alt = Rect::from_min_max(pos2(r.left(), r.bottom() - 52.0), r.max);
        if let Some((t, ilk)) = self.temiz.clone() {
            let p = ui.painter();
            let ham = self.tablo().map_or(0, |t| t.len() - self.ilk.min(t.len()));
            let n = t.len() - ilk.min(t.len());
            p.circle_filled(r.min + vec2(24.0, 26.0), 22.0, ton::bakir());
            p.text(r.min + vec2(24.0, 26.0), Align2::CENTER_CENTER, "\u{E73E}", tema::simge_yazi(20.0), ton::ustu());
            p.text(r.min + vec2(0.0, 62.0), Align2::LEFT_TOP, iki("Temizlendi", "All clean"), kalin(24.0), ton::yazi());
            let mut y = 100.0;
            let mut l = vec![ikif!("{} satır kaldı", "{} rows left", sayi(n as f64, 0))];
            if ham > n {
                l.push(ikif!("{} satır silindi", "{} rows removed", sayi((ham - n) as f64, 0)));
            }
            let d = self.b.huc.iter().filter(|(k, x)| !self.b.satir.get(&k.0).is_some_and(|t| self.ayar.ac[*t]) && (0..TUR).any(|t| x.0 >> t & 1 == 1 && self.ayar.ac[t])).count();
            if d > 0 {
                l.push(ikif!("{} hücre düzeldi", "{} cells fixed", sayi(d as f64, 0)));
            }
            for m in l {
                p.text(r.min + vec2(0.0, y), Align2::LEFT_TOP, m, yazi(15.0), ton::sonuk());
                y += 24.0;
            }
            ui.allocate_new_ui(UiBuilder::new().max_rect(alt.translate(vec2(0.0, -56.0))), |ui| {
                if tema::dugme(ui, "", iki("Geri dön", "Go back"), Tur::Sade, 44.0, r.width()).clicked() {
                    self.temiz = None;
                }
            });
            ui.allocate_new_ui(UiBuilder::new().max_rect(alt), |ui| {
                ui.add_enabled_ui(self.yaz.is_none(), |ui| {
                    if tema::dugme(ui, ikon::KAYDET, if self.yaz.is_some() { iki("Kaydediliyor", "Saving") } else if self.kaydedildi { iki("Yeniden kaydet", "Save again") } else { iki("Kaydet", "Save") }, Tur::Ana, 52.0, r.width()).clicked() {
                        let f = self.f.as_ref().unwrap();
                        let uz = if f.csv.is_some() { if dosya::uzanti(&f.yol) == "tsv" { "tsv" } else { "csv" } } else { "xlsx" };
                        let ad = f.yol.file_stem().map(|a| a.to_string_lossy().into_owned()).unwrap_or_default();
                        self.yer = Some(k.kaydet_yeri(iki("Temiz tabloyu kaydet", "Save the clean table"), &ikif!("{ad} temiz.{uz}", "{ad} clean.{uz}"), if uz == "xlsx" { "Excel" } else { "CSV" }, uz));
                    }
                });
            });
            return;
        }
        if !self.hazir {
            return;
        }
        let var = (0..TUR).any(|t| self.b.say[t] > 0);
        let ac = (0..TUR).any(|t| self.b.say[t] > 0 && self.ayar.ac[t]) && !(self.b.satir.is_empty() && self.b.huc.is_empty() && self.b.sutun.is_empty());
        if var {
            let mut alan = Rect::from_min_max(r.min, pos2(r.right(), alt.top() - 14.0));
            if self.b.cozulmez > 0 {
                let m = ikif!("{} hücre tarihe benzemiyor, olduğu gibi kalır.", "{} cells don't look like dates and stay as they are.", self.b.cozulmez);
                let g = ui.painter().layout(m, yazi(12.5), ton::sonuk(), r.width());
                alan.max.y -= g.size().y + 8.0;
                ui.painter().galley(pos2(r.left(), alt.top() - 12.0 - g.size().y), g, ton::sonuk());
            }
            self.kagitlar(ui, alan);
            ui.allocate_new_ui(UiBuilder::new().max_rect(alt), |ui| {
                ui.add_enabled_ui(ac && self.sil.is_none() && self.bak.is_none(), |ui| {
                    if tema::dugme(ui, "\u{E75C}", iki("Hepsini temizle", "Clean it all"), Tur::Ana, 52.0, r.width()).clicked() {
                        self.temizle(k);
                    }
                });
            });
        } else {
            let p = ui.painter();
            p.circle_filled(r.min + vec2(24.0, 26.0), 22.0, ton::bakir());
            p.text(r.min + vec2(24.0, 26.0), Align2::CENTER_CENTER, "\u{E73E}", tema::simge_yazi(20.0), ton::ustu());
            let g = p.layout(iki("Bu tablo zaten temiz", "This table is already clean").into(), kalin(21.0), ton::yazi(), r.width());
            p.galley(r.min + vec2(0.0, 62.0), g, ton::yazi());
        }
    }
}
/// Fazla boşluğun yerine soluk nokta koyar; tek boşluk olduğu gibi kalır.
fn boslugu_goster(m: &str) -> String {
    let c: Vec<char> = m.chars().collect();
    let bos = |i: usize| c.get(i).is_none_or(|c| c.is_whitespace() || matches!(c, '\u{200b}' | '\u{feff}' | '\u{2060}'));
    (0..c.len()).map(|i| if bos(i) && (i == 0 || bos(i + 1) || bos(i - 1)) { '·' } else if bos(i) { ' ' } else { c[i] }).collect()
}

impl Uygulama for Program {
    fn her_kare(&mut self, k: &mut Kabuk) {
        self.d.tik(&k.ctx);
        if k.cevap(2) {
            if let Some(y) = &self.cikti {
                dosya::ac(y);
            }
        }
        let gelen = k.birakilan();
        let gelen = if gelen.is_empty() { bitti(&mut self.sec, &k.ctx).unwrap_or_default() } else { gelen };
        if !gelen.is_empty() {
            let l = dosya::topla(&gelen, &tablo::UZANTILAR);
            match l.len() {
                0 => k.soyle(iki("Bu bir Excel ya da CSV dosyası değil.", "That isn't an Excel or CSV file.")),
                _ => {
                    if l.len() > 1 {
                        k.soyle(ikif!("Tek dosya açılır: {}", "One file at a time: {}", dosya::ad(&l[0])));
                    }
                    self.ac(k, l[0].clone());
                }
            }
        }
        match bitti(&mut self.oku, &k.ctx) {
            Some(Ok(f)) => {
                let ayni = self.f.as_ref().is_some_and(|e| e.yol == f.yol);
                if ayni {
                    k.soyle(iki("Dosya değişmiş, yeniden okundu.", "The file changed, so it was read again."));
                }
                let s = if ayni { self.sayfa.min(f.sayfalar.len() - 1) } else { 0 };
                self.f = Some(f);
                self.gec(s);
            }
            Some(Err(h)) => k.soyle(h),
            None => {}
        }
        if self.kirli && self.bak.is_none() {
            self.kirli = false;
            if let (Some(t), Some(f)) = (self.tablo(), &self.f) {
                let (a, ilk, csv) = (self.ayar.clone(), self.ilk, f.csv.is_some());
                self.bak = Some(Is::basla(&k.ctx, move |p| incele(&t, ilk, csv, &a, &|| p.durdu())));
            }
        }
        if let Some(b) = bitti(&mut self.bak, &k.ctx) {
            if !self.kirli {
                self.b = Arc::new(b);
                self.hazir = true;
            }
        }
        if let Some((t, i)) = bitti(&mut self.sil, &k.ctx) {
            self.temiz = Some((Arc::new(t), i));
            self.kaydedildi = false;
            self.git = Some(0);
        }
        if let Some(Some(y)) = bitti(&mut self.yer, &k.ctx) {
            if self.f.as_ref().is_some_and(|f| f.yol == y) {
                k.soyle(iki("Asıl dosyanın üstüne yazmıyorum. Başka bir ad seç.", "The original file is never overwritten. Pick another name."));
            } else {
                self.kaydet(k, y);
            }
        }
        match bitti(&mut self.yaz, &k.ctx) {
            Some(Ok(y)) => {
                k.soyle_dugme(ikif!("{} kaydedildi.", "{} saved.", dosya::ad(&y)), iki("Aç", "Open"), 2);
                self.cikti = Some(y);
                self.kaydedildi = true;
            }
            Some(Err(h)) if !h.is_empty() => k.soyle(h),
            _ => {}
        }
        let onde = k.ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if onde && !self.onde && self.oku.is_none() {
            if let Some(y) = self.f.as_ref().filter(|f| zaman(&f.yol).is_some_and(|z| Some(z) != f.zaman)).map(|f| f.yol.clone()) {
                self.ac(k, y);
            }
        }
        self.onde = onde;
    }
    fn ciz(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let r = ui.max_rect();
        ui.painter().rect_filled(r, 0.0, ton::zemin());
        let ic = r.shrink2(vec2(24.0, 18.0));
        let ust = Rect::from_min_size(ic.min, vec2(ic.width(), 38.0));
        let mut sayfa = None;
        ui.allocate_new_ui(UiBuilder::new().max_rect(ust).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if let Some(f) = &self.f {
                let g = kisalt(ui.painter(), &dosya::ad(&f.yol), kalin(18.0), ton::yazi(), 330.0);
                ui.label(g);
                ui.add_space(6.0);
                if f.adlar.len() > 1 {
                    let c = tema::dugme(ui, "\u{E8A9}", &f.adlar[self.sayfa], Tur::Yan, 34.0, 0.0);
                    let id = c.id.with("sayfalar");
                    if c.clicked() {
                        ui.memory_mut(|m| m.toggle_popup(id));
                    }
                    egui::popup_below_widget(ui, id, &c, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                        ui.set_width(230.0);
                        ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                            for (i, a) in f.adlar.iter().enumerate() {
                                if tema::menu_satiri(ui, "\u{E8A9}", a, i == self.sayfa).clicked() {
                                    sayfa = Some(i);
                                }
                            }
                        });
                    });
                }
                if tema::dugme(ui, "\u{E8E5}", iki("Başka dosya", "Another file"), Tur::Sade, 34.0, 0.0).clicked() {
                    self.sec = Some(k.sec(iki("Tabloyu seç", "Choose a table"), (iki("Tablolar", "Tables"), tablo::SUZGEC), Neyi::Tek));
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                k.ayar_dugmesi(ui, 36.0);
                if self.f.is_some() && tema::ikon_dugme(ui, ikon::KAPAT, iki("Dosyayı kapat", "Close the file"), Tur::Sade, 36.0, false).clicked() {
                    self.kapat();
                }
            });
        });
        if let Some(s) = sayfa {
            self.gec(s);
        }
        if self.f.is_none() {
            return self.bos_ekran(ui, k, ic);
        }
        let govde = Rect::from_min_max(pos2(ic.left(), ust.bottom() + 14.0), ic.max);
        self.tablo_ciz(ui, Rect::from_min_max(govde.min, pos2(govde.right() - SAG - 20.0, govde.bottom())));
        self.sag(ui, k, Rect::from_min_max(pos2(govde.right() - SAG, govde.top()), govde.max));
    }
    fn dil_degisti(&mut self, _: &mut Kabuk) {
        self.kirli = self.f.is_some();
        self.temiz = None;
    }
    fn ayarlar(&mut self, _: &mut Ui, _: &mut Kabuk) {}
}
impl Program {
    fn bos_ekran(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) {
        let p = ui.painter().clone();
        let o = pos2(r.center().x, r.center().y - 62.0);
        // Küçük örnek: ne bulacağını tablo kendisi anlatır.
        let en = 380.0;
        let t = Rect::from_min_size(pos2(o.x - en / 2.0, o.y - 108.0), vec2(en, 194.0));
        p.rect_filled(t.translate(vec2(0.0, 3.0)).expand(2.0), 10.0, Color32::from_black_alpha(14));
        p.rect_filled(t, 9.0, ton::kart());
        p.rect_filled(Rect::from_min_size(t.min, vec2(en, 32.0)), Rounding { nw: 9.0, ne: 9.0, ..Default::default() }, ton::koyu());
        let ks = [18.0, 230.0];
        for (x, m) in ks.iter().zip([iki("Ad", "Name"), iki("Tarih", "Date")]) {
            p.text(t.min + vec2(*x, 16.0), Align2::LEFT_CENTER, m, kalin(14.0), ton::ustunde(ton::koyu()));
        }
        let (duz, bozuk) = (iki("03.01.2026", "2026-01-03"), iki("4/1/26", "Jan 4, 26"));
        let l = [("Ayşe Kaya", duz, 0), ("Ayşe Kaya", duz, 1), ("·Mert···Demir", bozuk, 2), ("Selin Ak", iki("05.01.2026", "2026-01-05"), 0)];
        for (i, (a, b, d)) in l.into_iter().enumerate() {
            let y = t.top() + 32.0 + i as f32 * 40.0;
            let a = if corseus_ortak::dil::ingilizce() { ["Emma Clark", "Emma Clark", "·Liam···Turner", "Ava Reed"][i] } else { a };
            if d == 1 {
                p.rect_filled(Rect::from_min_size(pos2(t.left(), y), vec2(en, 40.0)), 0.0, ton::karistir(ton::kart(), ton::renk(KAGIT[CIFT]), 0.6));
            }
            for (x, m, z) in [(ks[0], a, KAGIT[BOSLUK]), (ks[1], b, KAGIT[TARIH])] {
                let c = if d == 1 { ton::okunur(Color32::from_rgb(0xA6, 0x5A, 0x55), ton::renk(KAGIT[CIFT]), 4.5) } else if d == 2 { MUREKKEP } else { ton::yazi() };
                let g = p.layout_no_wrap(m.into(), yazi(14.5), c);
                let gr = Rect::from_min_size(pos2(t.left() + x, y + 20.0 - g.size().y / 2.0), g.size());
                if d == 2 {
                    p.rect_filled(gr.expand2(vec2(8.0, 3.0)), 6.0, ton::renk(z));
                }
                p.galley(gr.min, g, c);
                if d == 1 {
                    p.hline(gr.x_range(), gr.center().y + 1.0, Stroke::new(1.2_f32, c));
                }
            }
        }
        p.text(pos2(o.x, o.y + 112.0), Align2::CENTER_TOP, iki("Excel dosyanı buraya bırak", "Drop your Excel file here"), kalin(24.0), ton::yazi());
        p.text(pos2(o.x, o.y + 148.0), Align2::CENTER_TOP, iki("Çift satırları, fazla boşlukları ve bozuk tarihleri bulur.", "It finds duplicate rows, extra spaces and messy dates."), yazi(15.0), ton::sonuk());
        let b = Rect::from_center_size(pos2(o.x, o.y + 206.0), vec2(190.0, 46.0));
        ui.allocate_new_ui(UiBuilder::new().max_rect(b), |ui| {
            if tema::dugme(ui, "\u{E8E5}", if self.oku.is_some() { iki("Okunuyor", "Reading") } else { iki("Dosya seç", "Choose a file") }, Tur::Ana, 46.0, 190.0).clicked() && self.oku.is_none() {
                self.sec = Some(k.sec(iki("Tabloyu seç", "Choose a table"), (iki("Tablolar", "Tables"), tablo::SUZGEC), Neyi::Tek));
            }
        });
    }
}