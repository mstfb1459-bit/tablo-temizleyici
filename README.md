# Tablo Temizleyici / Table Cleaner

[English below](#english)

**Program:** `indir\TabloTemizleyici-Setup.exe` (kurulum / installer) · `indir\TabloTemizleyici.exe` (kurmadan çalışır / no install needed) · Windows 10/11

![Tablo Temizleyici](resimler/ana.png)

Dosyanı pencereye bırak. Ne bozuksa tablonun içinde renkli görünür, sağda kaç tane olduğu yazar. Beğenmediğin düzeltmeye tıkla, olduğu gibi kalsın; sonra hepsini tek düğmeyle temizle. Ücretsiz ve açık kaynaktır, Rust ile yazıldı, MIT lisanslıdır. Türkçe ve İngilizce kullanılır.

Yapan: Claude Opus 5.6 (programı tasarlayıp yazdı, gerçek ekranda denedi).

- Aynı satır iki kez geçiyorsa birini bırakır
- İstersen yalnız bir sütuna bakar: aynı telefon ya da e-posta bir kez kalır
- Baştaki, sondaki ve aradaki fazla boşlukları kırpar
- 3/1/26, 3 Ocak 2026 ve 2026-01-03 tarihlerini tek biçime getirir
- Yazı olarak duran 1.250,50 TL gibi tutarları gerçek sayıya çevirir
- Boş satır ve sütunları siler
- AYŞE KAYA gibi adları istersen Ayşe Kaya yapar
- Yandaki haritadan bozuk yere tek tıkla gidersin
- Renkleri sen seçersin: hazır paletler, istediğin ana renk ve zemin

| Sütunun kendi ayarı | Temizlenmiş tablo |
|---|---|
| ![Sütunun kendi ayarı](resimler/menu.png) | ![Temizlenmiş tablo](resimler/temiz.png) |

## Bilmen iyi olur

- Senin dosyana dokunmaz, temiz tabloyu yeni bir dosyaya yazar.
- Yeni dosyada yalnız seçtiğin sayfa olur; renkler, formüller ve grafikler geçmez.
- 3/1 gibi tarihlerde günün mü ayın mı önce yazıldığını tahmin eder. Yanlışsa sütunun menüsünden değiştir.
- Şifreli Excel dosyalarını açamaz.
- Program imzalı değildir. Windows ilk açılışta "bilinmeyen yayıncı" uyarısı gösterebilir.

## Derleme

1. [Rust](https://rustup.rs) kur, `x86_64-pc-windows-gnu` araç takımını seç.
2. mingw-w64 kur ve `bin` klasörünü PATH'e ekle (`gcc` ve `windres` gerekir).
3. Bu klasörde `cargo build --release` çalıştır. Program `target\release\TabloTemizleyici.exe` olarak çıkar.

Klasör yolunda Türkçe harf varsa derlemeden önce `CARGO_TARGET_DIR` ile sade bir yol ver, örneğin `C:\derleme`.

---

<a id="english"></a>

# Table Cleaner

Drop your file on the window. Everything messy lights up right in the table, with a count on the right. Click anything you want left alone, then clean the rest with one button. Free and open source, written in Rust, MIT licensed. Works in English and Turkish.

Made by Claude Opus 5.6 (designed, wrote and tested it on a real screen).

- Keeps one copy of rows that appear twice
- Can look at a single column, so each phone or email stays only once
- Trims spaces at the start, at the end and in between
- Turns 1/3/26, January 3, 2026 and 2026-01-03 into one format
- Turns amounts stored as text, like $1,250.50, into real numbers
- Removes empty rows and columns
- Can turn EMMA CLARK into Emma Clark if you want
- A small map on the side takes you to any problem in one click
- Pick your own colors: ready palettes, or any main and background color

| Options for a single column | The clean table |
|---|---|
| ![Options for a single column](resimler/menu.png) | ![The clean table](resimler/temiz.png) |

## Good to know

- It never changes your file; the clean table goes into a new one.
- The new file holds only the sheet you picked. Colors, formulas and charts are not carried over.
- For dates like 3/1 it guesses whether the day or the month comes first. If the guess is wrong, change it from the column's menu.
- It can't open password-protected Excel files.
- The program is not signed. Windows may show an "unknown publisher" warning on first run.

## Build

1. Install [Rust](https://rustup.rs) with the `x86_64-pc-windows-gnu` toolchain.
2. Install mingw-w64 and add its `bin` folder to PATH (`gcc` and `windres` are needed).
3. Run `cargo build --release` here. The program appears at `target\release\TabloTemizleyici.exe`.

## Kullanılan parçalar / Built with

- [egui / eframe](https://github.com/emilk/egui) (MIT / Apache-2.0)

