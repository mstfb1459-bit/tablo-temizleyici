//! Tablodaki kirleri bulur ve temiz hâlini kurar. Ekrandan bağımsızdır.

use corseus_ortak::{
    dil::ingilizce,
    tablo::{gune, sayi_mi, tarih_mi, Huc},
};
use std::collections::{HashMap, HashSet};

/// Kir türleri; aynı zamanda sayaçların sırası.
pub const CIFT: usize = 0;
pub const BOSLUK: usize = 1;
pub const TARIH: usize = 2;
pub const SAYI: usize = 3;
pub const SATIR: usize = 4;
pub const SUTUN: usize = 5;
pub const HARF: usize = 6;
pub const TUR: usize = 7;

#[derive(Clone, Debug)]
pub struct Ayar {
    pub ac: [bool; TUR],
    /// Çiftler yalnız bu sütuna bakılarak bulunur.
    pub cift: Option<usize>,
    /// Kullanıcının seçtiği gün/ay sırası (sütun → önce ay).
    pub ay_once: HashMap<usize, bool>,
    /// Dokunulmayacak hücreler; satırın kendisi için sütun `TUM`.
    pub birak: HashSet<(u32, u32)>,
}
impl Default for Ayar {
    fn default() -> Self {
        Ayar { ac: [true, true, true, true, true, true, false], cift: None, ay_once: HashMap::new(), birak: HashSet::new() }
    }
}
pub const TUM: u32 = u32::MAX;

#[derive(Default, Debug)]
pub struct Bulgu {
    pub say: [usize; TUR],
    /// Satırın türü: CIFT ya da SATIR.
    pub satir: HashMap<u32, usize>,
    /// Hücredeki kirler (bit bit) ve düzeltilmiş hâli.
    pub huc: HashMap<(u32, u32), (u8, Huc)>,
    pub sutun: Vec<usize>,
    /// Tarih sütunları ve okunan sıra (önce ay mı).
    pub tarih: HashMap<usize, bool>,
    /// Tarih sütununda tarihe benzemeyen hücre.
    pub cozulmez: usize,
}

/// Başlık satırı: tablonun enini dolduran ilk yazı satırı.
pub fn baslik_bul(s: &[Vec<Huc>]) -> Option<usize> {
    let dolu = |r: &Vec<Huc>| r.iter().filter(|h| !h.bos()).count();
    let en = s.iter().take(60).map(dolu).max().unwrap_or(0);
    let i = s.iter().take(25).position(|r| dolu(r) * 10 >= en * 6 && dolu(r) > 0)?;
    let veri = |h: &Huc| match h {
        Huc::Yazi(m) => tarih_mi(m, false).is_some() || sayi_mi(m, true).or(sayi_mi(m, false)).is_some_and(|n| !(1990.0..2100.0).contains(&n)),
        Huc::Bos => false,
        Huc::Sayi(n) => !(1990.0..2100.0).contains(n) || n.fract() != 0.0,
        _ => true,
    };
    if s[i].iter().any(veri) || !s[i].iter().any(|h| matches!(h, Huc::Yazi(m) if m.chars().any(char::is_alphabetic))) {
        return None;
    }
    let alt = s.get(i + 1)?;
    alt.iter().zip(&s[i]).any(|(a, b)| !a.bos() && a != b).then_some(i)
}

/// Baştaki, sondaki ve ardışık boşluklar; görünmeyen harfler de gider. Hücre içi satırlar kalır.
fn kirp(m: &str) -> String {
    let mut o = String::with_capacity(m.len());
    for (i, s) in m.trim().split('\n').enumerate() {
        if i > 0 {
            o.push('\n');
        }
        let mut ilk = true;
        for p in s.split(|c: char| c.is_whitespace() || matches!(c, '\u{200b}' | '\u{feff}' | '\u{2060}')).filter(|p| !p.is_empty()) {
            if !ilk {
                o.push(' ');
            }
            ilk = false;
            o += p;
        }
    }
    o
}
fn kucuk(m: &str) -> impl Iterator<Item = char> + '_ {
    m.chars().flat_map(char::to_lowercase).filter(|c| *c != '\u{307}').map(|c| if c == 'ı' { 'i' } else { c })
}
/// DENİZ ER → Deniz Er
fn bas_harf(m: &str) -> String {
    let tr = !ingilizce();
    let mut bas = true;
    let mut o = String::new();
    for c in m.chars() {
        match (c, bas) {
            ('i', true) if tr => o.push('İ'),
            ('I', false) if tr => o.push('ı'),
            (_, true) => o.extend(c.to_uppercase()),
            _ => o.extend(c.to_lowercase().filter(|c| *c != '\u{307}')),
        }
        bas = !c.is_alphanumeric() && c != '\'' && c != '’';
    }
    o
}
fn tek_boy(m: &str) -> bool {
    let h = m.chars().filter(|c| c.is_alphabetic()).count();
    let b = m.chars().filter(|c| c.is_uppercase()).count();
    h >= 3 && (b == h || b == 0)
}

const DUZEN: [(&str, bool); 6] = [("%d.%m.%Y", false), ("%d/%m/%Y", false), ("%Y-%m-%d", false), ("%m/%d/%Y", true), ("%d-%m-%Y", false), ("%m-%d-%Y", true)];

enum Sut {
    Yazi,
    /// Önce ay mı, CSV'de yazılacak düzen.
    Tarih(bool, &'static str),
    /// Ondalık virgül mü, para birimi atılır mı.
    Sayi(bool, bool),
    Ad,
}

/// `yazi`: CSV gibi her hücresi yazı olan tablo; düzeltilen değer de yazı olarak kalır.
pub fn incele(l: &[Vec<Huc>], ilk: usize, yazi: bool, a: &Ayar, dur: &dyn Fn() -> bool) -> Bulgu {
    let mut b = Bulgu::default();
    let en = l.iter().map(Vec::len).max().unwrap_or(0);
    let g = &l[ilk.min(l.len())..];
    let sut: Vec<Sut> = (0..en)
        .map(|j| {
            if dur() {
                return Sut::Yazi;
            }
            let (mut dolu, mut tarih, mut gercek, mut ay, mut gun) = (0usize, 0usize, 0usize, 0usize, 0usize);
            let (mut sv, mut sn, mut sg, mut bas, mut kel) = (0usize, 0usize, 0usize, 0usize, 0usize);
            let mut duz = [0usize; DUZEN.len()];
            // Dolar ile lira karışıksa birimler atılmaz, anlam bozulur.
            let bir: HashSet<&str> = g.iter().filter_map(|r| r.get(j)).filter_map(|h| if let Huc::Yazi(m) = h { para(m).map(|p| p.0) } else { None }).collect();
            let tek = bir.len() == 1;
            for h in g.iter().filter_map(|r| r.get(j)).filter(|h| !h.bos()) {
                dolu += 1;
                match h {
                    Huc::Tarih(_) => gercek += 1,
                    Huc::Sayi(_) => sg += 1,
                    Huc::Yazi(m) => {
                        let m = m.trim();
                        if tarih_mi(m, false).is_some() || tarih_mi(m, true).is_some() {
                            tarih += 1;
                            let p: Vec<&str> = m.split(['.', '/', '-', ' ']).collect();
                            if p.len() >= 3 && p[0].len() <= 2 {
                                if let (Ok(x), Ok(y)) = (p[0].parse::<u32>(), p[1].parse::<u32>()) {
                                    gun += (x > 12) as usize;
                                    ay += (y > 12) as usize;
                                }
                            }
                            for (i, (d, _)) in DUZEN.iter().enumerate() {
                                duz[i] += (m.len() == 10 && chrono_oku(m, d)) as usize;
                            }
                        }
                        let m = para(m).filter(|_| tek).map_or(m, |p| p.1);
                        sv += sayi_yazi(m, true).is_some() as usize;
                        sn += sayi_yazi(m, false).is_some() as usize;
                        if m.chars().filter(|c| c.is_alphabetic()).count() >= 3 && !m.chars().any(|c| c.is_ascii_digit()) {
                            kel += 1;
                            bas += (bas_harf(m) == m) as usize;
                        }
                    }
                    _ => {}
                }
            }
            if dolu == 0 {
                return Sut::Yazi;
            }
            if (tarih + gercek) * 10 >= dolu * 6 {
                let once = a.ay_once.get(&j).copied().unwrap_or(if ay != gun { ay > gun } else { ingilizce() && duz[0] == 0 });
                let i = (0..DUZEN.len()).filter(|i| duz[*i] > 0 && (DUZEN[*i].1 == once || *i == 2)).max_by_key(|i| (duz[*i], usize::MAX - i));
                b.tarih.insert(j, once);
                return Sut::Tarih(once, i.map_or(if ingilizce() { "%Y-%m-%d" } else { "%d.%m.%Y" }, |i| DUZEN[i].0));
            }
            if (sv.max(sn) + sg) * 10 >= dolu * 7 && sv.max(sn) > 0 {
                return Sut::Sayi(if sv == sn { !ingilizce() } else { sv > sn }, tek);
            }
            if bas * 10 >= dolu * 6 && bas < kel {
                return Sut::Ad;
            }
            Sut::Yazi
        })
        .collect();
    b.sutun = (0..en).filter(|j| l.iter().all(|r| r.get(*j).is_none_or(Huc::bos))).collect();
    b.say[SUTUN] = b.sutun.len();

    let mut gorulen: HashSet<String> = HashSet::new();
    for (i, r) in l.iter().enumerate().skip(ilk) {
        if i % 1024 == 0 && dur() {
            return b;
        }
        let i = i as u32;
        let satir_birak = a.birak.contains(&(i, TUM));
        if r.iter().all(Huc::bos) {
            b.say[SATIR] += 1;
            if !satir_birak {
                b.satir.insert(i, SATIR);
            }
            continue;
        }
        let mut anahtar = String::new();
        for (j, h) in r.iter().enumerate() {
            let (mut bit, mut v, mut tam) = (0u8, h.clone(), h.clone());
            if let Huc::Yazi(m) = h {
                let k = kirp(m);
                let mut koy = |tur: usize, h: Huc| {
                    bit |= 1 << tur;
                    if a.ac[tur] {
                        v = h.clone();
                    }
                    tam = h;
                };
                if k != *m {
                    koy(BOSLUK, if k.is_empty() { Huc::Bos } else { Huc::Yazi(k.clone()) });
                }
                match &sut[j] {
                    Sut::Tarih(once, duz) if !k.is_empty() => match tarih_mi(&k, *once).or_else(|| tarih_mi(&k, !*once)) {
                        Some(t) if yazi => {
                            let y = gune(t).map(|g| g.format(if t.fract() == 0.0 { duz.to_string() } else { format!("{duz} %H:%M") }.as_str()).to_string()).unwrap_or_default();
                            // Saati saniyesiyle yazılmış olan zaten düzgündür.
                            if y != k && !(t.fract() != 0.0 && k.starts_with(&y)) {
                                koy(TARIH, Huc::Yazi(y));
                            }
                        }
                        Some(t) => koy(TARIH, Huc::Tarih(t)),
                        None => b.cozulmez += 1,
                    },
                    Sut::Sayi(virgul, birim) => {
                        let p = para(&k).filter(|_| *birim).map(|p| p.1);
                        let s = p.unwrap_or(&k);
                        if yazi {
                            // Çoğunluk 1.250,50 yazmışsa 1250.50 de öyle yazılır.
                            if sayi_yazi(s, *virgul).is_some() {
                                if p.is_some() {
                                    koy(SAYI, Huc::Yazi(s.into()));
                                }
                            } else {
                                if let Some(n) = sayi_yazi(s, !virgul) {
                                    let n = format!("{n}");
                                    koy(SAYI, Huc::Yazi(if *virgul { n.replace('.', ",") } else { n }));
                                }
                            }
                        } else if let Some(n) = sayi_yazi(s, *virgul).or_else(|| sayi_yazi(s, !virgul)) {
                            koy(SAYI, Huc::Sayi(n));
                        }
                    }
                    Sut::Ad if tek_boy(&k) => {
                        let y = bas_harf(&k);
                        if y != k {
                            koy(HARF, Huc::Yazi(y));
                        }
                    }
                    _ => {}
                }
            }
            if a.cift.is_none_or(|c| c == j) {
                // CSV'de 1.250,5 ile 1250,50 aynı tutardır.
                let sayi = match (&sut[j], &tam) {
                    (Sut::Sayi(v, _), Huc::Yazi(m)) => sayi_yazi(m, *v),
                    _ => None,
                };
                match sayi {
                    Some(n) => anahtar += &n.to_string(),
                    None => anahtar.extend(kucuk(&tam.metin())),
                }
                anahtar.push('\u{1f}');
            }
            if bit != 0 {
                for (t, s) in b.say.iter_mut().enumerate() {
                    *s += (bit >> t & 1) as usize;
                }
                if a.birak.contains(&(i, j as u32)) {
                    continue;
                }
                b.huc.insert((i, j as u32), (bit, v));
            }
        }
        // Kısa kalan satırın sonundaki boş hücreler fark sayılmaz.
        let anahtar = anahtar.trim_end_matches('\u{1f}');
        if anahtar.is_empty() {
            continue;
        }
        if !gorulen.insert(anahtar.to_string()) {
            b.say[CIFT] += 1;
            if !satir_birak {
                b.satir.insert(i, CIFT);
            }
        }
    }
    b
}
fn chrono_oku(m: &str, d: &str) -> bool {
    corseus_ortak::chrono::NaiveDate::parse_from_str(m, d).is_ok()
}
/// Para birimi ve kalan sayı: "1.250,50 TL" → ("₺", "1.250,50")
fn para(m: &str) -> Option<(&'static str, &str)> {
    let m = m.trim();
    for (ad, bir) in [("₺", "₺"), ("TL", "₺"), ("TRY", "₺"), ("$", "$"), ("USD", "$"), ("€", "€"), ("EUR", "€"), ("£", "£"), ("GBP", "£")] {
        let bas = m.get(..ad.len()).filter(|b| b.eq_ignore_ascii_case(ad)).map(|_| &m[ad.len()..]);
        let son = m.len().checked_sub(ad.len()).and_then(|i| m.get(i..).filter(|b| b.eq_ignore_ascii_case(ad)).map(|_| &m[..i]));
        if let Some(k) = bas.or(son).map(str::trim).filter(|k| k.bytes().any(|b| b.is_ascii_digit())) {
            return Some((bir, k));
        }
    }
    None
}
/// Telefon ve numara gibi uzun rakamlar sayı sayılmaz.
fn sayi_yazi(m: &str, virgul: bool) -> Option<f64> {
    if m.len() >= 10 && m.bytes().all(|b| b.is_ascii_digit()) { None } else { sayi_mi(m, virgul) }
}

/// Seçilen temizlikler uygulanmış tablo.
pub fn temizle(l: &[Vec<Huc>], b: &Bulgu, a: &Ayar) -> Vec<Vec<Huc>> {
    l.iter()
        .enumerate()
        .filter(|(i, _)| b.satir.get(&(*i as u32)).is_none_or(|t| !a.ac[*t]))
        .map(|(i, r)| {
            r.iter()
                .enumerate()
                .filter(|(j, _)| !a.ac[SUTUN] || b.sutun.binary_search(j).is_err())
                .map(|(j, h)| b.huc.get(&(i as u32, j as u32)).map_or_else(|| h.clone(), |x| x.1.clone()))
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod test {
    use super::*;
    use corseus_ortak::tablo::{csv, csv_coz, Csv};
    fn tablo(m: &str) -> Vec<Vec<Huc>> {
        csv_coz(m, ';', usize::MAX).into_iter().map(|s| s.into_iter().map(|h| if h.is_empty() { Huc::Bos } else { Huc::Yazi(h) }).collect()).collect()
    }
    fn yaz(l: &[Vec<Huc>]) -> String {
        csv(l, Csv { ayrac: ';' }).trim_start_matches('\u{feff}').replace("\r\n", "|")
    }
    const T: &str = "Ad;Telefon;Tarih;;Tutar\nAyşe Kaya;0555 010 20 30;03.01.2026;;1.250,50\nAyşe Kaya;0555 010 20 30;03.01.2026;;1.250,50\n Mert   Demir;0555 111;4/1/26;;75,5\nSelin Ak;5550001122;2026-01-05;;75.25\nDeniz Er;0555 4;06.01.2026;;10\nDENİZ ER ;0555 4;6 ocak 26;;10\n;;;;\nCan Öz;0555 7;bilinmiyor;;20\n";
    #[test]
    fn hepsi() {
        let l = tablo(T);
        assert_eq!(baslik_bul(&l), Some(0));
        let a = Ayar::default();
        let b = incele(&l, 1, true, &a, &|| false);
        assert_eq!(b.say, [2, 2, 3, 1, 1, 1, 1], "{b:?}");
        assert_eq!(b.cozulmez, 1);
        assert_eq!(yaz(&temizle(&l, &b, &a)), "Ad;Telefon;Tarih;Tutar|Ayşe Kaya;0555 010 20 30;03.01.2026;1.250,50|Mert Demir;0555 111;04.01.2026;75,5|Selin Ak;5550001122;05.01.2026;75,25|Deniz Er;0555 4;06.01.2026;10|Can Öz;0555 7;bilinmiyor;20|");
    }
    #[test]
    fn birimler() {
        let sut = |m: &str| {
            let l = tablo(m);
            let a = Ayar::default();
            yaz(&temizle(&l, &incele(&l, 1, true, &a, &|| false), &a))
        };
        assert_eq!(sut("A;Tutar\na;1.250,50 TL\nb;₺75,5\nc;12\n"), "A;Tutar|a;1.250,50|b;75,5|c;12|");
        assert_eq!(sut("A;Tutar\na;50 TL\nb;$75,5\nc;12\n"), "A;Tutar|a;50 TL|b;$75,5|c;12|");
        assert_eq!(sut("A;Tutar\na;1.250,5\nA ;1250,50\nc;12\n"), "A;Tutar|a;1.250,5|c;12|");
        assert_eq!((para("TL"), para("5 try"), para("Trysa 5")), (None, Some(("₺", "5")), Some(("₺", "sa 5"))));
    }
    #[test]
    fn secmeli() {
        let l = tablo(T);
        let mut a = Ayar { ac: [false; TUR], ..Default::default() };
        let b = incele(&l, 1, true, &a, &|| false);
        assert_eq!(temizle(&l, &b, &a), l);
        a.ac[HARF] = true;
        a.birak.insert((2, TUM));
        let b = incele(&l, 1, true, &a, &|| false);
        let t = temizle(&l, &b, &a);
        assert_eq!((t.len(), t[6][0].metin().into_owned(), b.satir.contains_key(&2)), (l.len(), "Deniz Er".into(), false));
        let l = tablo("Eposta;Ad\na@x.com;Ali\nb@x.com;Veli\nA@x.com;Ali K\n;Boş\n;Boş2\n");
        let b = incele(&l, 1, true, &Ayar { cift: Some(0), ..Default::default() }, &|| false);
        assert_eq!(b.satir, HashMap::from([(3, CIFT)]));
    }
    #[test]
    fn excel_turleri() {
        let y = |m: &str| Huc::Yazi(m.into());
        let l = vec![vec![y("Gün"), y("Tutar")], vec![Huc::Tarih(46025.0), Huc::Sayi(5.0)], vec![y("4.1.2026"), y("12,5")], vec![Huc::Tarih(46027.0), Huc::Sayi(7.0)], vec![Huc::Tarih(46027.0), Huc::Sayi(8.0)]];
        let a = Ayar::default();
        let b = incele(&l, 1, false, &a, &|| false);
        assert_eq!(temizle(&l, &b, &a)[2], vec![Huc::Tarih(46026.0), Huc::Sayi(12.5)]);
        // Ay önce yazan sütun, 13'ten büyük günden anlaşılır.
        let l = tablo("Date\n1/23/2026\n2/3/2026\n12/11/2026\n");
        let b = incele(&l, 1, true, &a, &|| false);
        assert_eq!(b.tarih, HashMap::from([(0, true)]));
        assert!(baslik_bul(&tablo("1;2\n3;4\n")).is_none());
    }
}