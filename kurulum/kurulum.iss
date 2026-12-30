; Tablo Temizleyici kurulum programı: ISCC /DKaynak=<release klasörü> kurulum.iss
#define Ad "Tablo Temizleyici"
#define Kimlik "2FE095E1-460E-5F9B-BD67-6EB6C9B21638"
#define Exe "TabloTemizleyici.exe"
#ifndef Kaynak
  #define Kaynak SourcePath + "..\target\release"
#endif
#define Surum GetStringFileInfo(Kaynak + "\" + Exe, "ProductVersion")
#define Site "https://github.com/mstfb1459-bit/tablo-temizleyici"
#ifndef Cikti
  #define Cikti SourcePath + "..\indir"
#endif
#define CiktiAdi "TabloTemizleyici-Setup"
#define Simge SourcePath + "logo.ico"
#define Resim SourcePath + "logo.png"
#define YanResim SourcePath + "yan.png"
#define Kilit "Local\Corseus.TabloTemizleyici"
#define Veri "{localappdata}\Corseus\TabloTemizleyici"

#include "sablon.iss"

[Files]
Source: "{#Kaynak}\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
