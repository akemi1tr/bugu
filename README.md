<h1 align="center">Buğu</h1>

<p align="center">
  Windows 11'i macOS gibi gösteren, sıvı camlı, hafif bir masaüstü.<br>
  Dock, dinamik ada, üst bar, widget'lar ve paneller. Tek <code>exe</code>, Rust ile yazıldı.
</p>

<p align="center">
  <a href="https://github.com/akemi1tr/bugu/releases/latest/download/Bugu-Setup.exe"><b>⬇ Buğu'yu indir</b></a>
  &nbsp;·&nbsp; <a href="#kurulum">Kurulum</a>
  &nbsp;·&nbsp; <a href="#kısayollar">Kısayollar</a>
  &nbsp;·&nbsp; <a href="BENIOKU.txt">Bütün ayrıntılar</a>
</p>

<p align="center"><img src="gorseller/masaustu.jpg" alt="Buğu masaüstü: üstte ada ve durum çubuğu, altta penguenli ve karlı dock, yanlarda cam widget'lar" width="100%"></p>

Buğu, Windows'un üstüne giyilir: görev çubuğunun yerine dock ve üst bar gelir. Windows dosyalarına
dokunmaz, kapatınca eski görünüm geri döner.

## Sıvı cam

Cam bir resim değil: arkasındaki pencereyi ve videoyu canlı büker, kenarında ışığı kırar. Arkası parlaksa
yazı koyulaşır, koyuysa beyazlar. Kırılma, bulanıklık, renk ayrışması, ışık ve saydamlık ayrı ayrı
ayarlanır. Hareketli duvar kâğıtlarıyla (Wallpaper Engine gibi) da çalışır.

## Dock

<p align="center"><img src="gorseller/dock.jpg" alt="Altı dock stili: cam, siyah, adalar, baloncuk, neon, yalın" width="620"></p>

- Simgeleri sürükleyerek sırala, sabitle, kaldır; üstüne dosya bırak, o uygulamayla açılsın
- Fare gelince büyür, bekleyince açık pencerelerin önizlemesi çıkar
- Küçülen pencere macOS'taki gibi simgesine akar (cin lambası efekti)
- Okunmamış sayısı kırmızı rozet, indirme ilerlemesi çubuk olarak simgede görünür
- Altı stil, mevsime göre kar, ışık ve yaprak; üstünde gezip karla oynayan bir penguen

## Dinamik ada

<p align="center"><img src="gorseller/ada.jpg" alt="Açık ada: çalan şarkı, dalga ve kelime kelime akan söz" width="520"></p>

- Üstüne gelince açılır: müzik, sayaç ve odak, dosya rafı, sistem özeti, ses ve mikrofon
- Şarkı sözleri kelime kelime akar, efekti şarkının havasına göre değişir
- Windows bildirimleri, hatırlatmalar, kulaklık şarjı, mikrofon ve kamera uyarısı
- Her ekranda bir tane durur; istersen tek ada yapılır

## Hava durumu

<p align="center"><img src="gorseller/hava.jpg" alt="Hava durumu ekranı: 24 saatlik eğri, 10 günlük tahmin, rüzgâr, güneş, nem, UV, yağış ve basınç" width="720"></p>

Masaüstündeki hava widget'ına tıkla: 24 saatlik eğri, 10 günlük tahmin, rüzgâr, güneşin doğuşu ve batışı,
nem, UV, yağış ve basınç.

## Görev yöneticisi ve pano

| Görev yöneticisi | Pano geçmişi |
| :---: | :---: |
| <img src="gorseller/sistem.jpg" alt="Görev yöneticisi: işlemci, RAM, ekran kartı ve ağ grafikleri" width="400"> | <img src="gorseller/pano.jpg" alt="Pano geçmişi: yazı, resim, renk ve dosyalar, sağda büyük önizleme" width="430"> |
| İşlemci, RAM, ekran kartı ve ağ. Canlı ya da 30 güne kadar geçmiş; uygulamalar ve arka plan ayrı. | Yazı, resim, renk ve dosya. Yazarak ara, Enter'a bas, çalıştığın yere yapışsın. |

## Paneller

| Başlat menüsü | Hızlı ayarlar | Ses ve mikrofon |
| :---: | :---: | :---: |
| <img src="gorseller/baslat.jpg" alt="Başlat menüsü" width="320"> | <img src="gorseller/hizli.jpg" alt="Hızlı ayarlar" width="220"> | <img src="gorseller/ses.jpg" alt="Ses paneli: her uygulama için ayrı ses" width="230"> |

| Takvim | Arka planlar | Temalar |
| :---: | :---: | :---: |
| <img src="gorseller/takvim.jpg" alt="Takvim ve hava durumu" width="230"> | <img src="gorseller/arkaplan.jpg" alt="Arka planlar: kodla çizilen sahneler ve galeri" width="250"> | <img src="gorseller/tema.jpg" alt="Temalar" width="230"> |

| Yapay zeka | Dock stili ve fare oku | Ayarlar |
| :---: | :---: | :---: |
| <img src="gorseller/yapayzeka.jpg" alt="Yapay zeka paneli" width="290"> | <img src="gorseller/stil.jpg" alt="Dock stili ve fare oku paneli" width="250"> | <img src="gorseller/ayarlar.jpg" alt="Ayarlar" width="210"> |

## Bir de bunlar var

- **Hızlı arama:** uygulama, dosya, hesap makinesi (`250*18 + %20`) ve birim çevirme (`10 mil km`)
- **Widget'lar:** saat, hava, sistem, müzik, takvim, odak, su, gün yazısı ve şarkı sözü
- **Yapılacaklar:** `her pazartesi 09:00 rapor` ya da `10 dk sonra çayı kapat` yaz, saati gelince ada söyler
- **Ekrandan yazı kopyalama ve renk alma:** resimde, videoda, seçilemeyen her yerde
- **Yapay zeka:** ekrandan bir yer seç, sor; kendi anahtarınla ya da bilgisayarındaki Ollama ile
- **Pencereler:** Alt'a basılı tutup neresinden istersen taşı, istediğini hep üstte tut
- **Oyun modu:** oyunda bildirimler susar, dock ve bar çekilir
- **Dil:** Türkçe ve Azerbaycan Türkçesi; Ayarlar > Görünüm > Dil
- **Birden çok ekran:** dock, bar ve ada her ekranda; paneller düğmesine bastığın ekranda açılır

## Kurulum

Windows 11 (64 bit) gerekir. Başka bir şey kurmana gerek yok.

<p align="center"><img src="gorseller/kurulum.jpg" alt="Buğu'nun kurulum ekranı" width="520"></p>

1. **[Bugu-Setup.exe](https://github.com/akemi1tr/bugu/releases/latest/download/Bugu-Setup.exe)** dosyasını indir ve aç.
2. Windows "bilgisayarınızı korudu" derse: **Ek bilgi > Yine de çalıştır**. Program imzalı olmadığı için sorar.
3. **Kur**'a bas. Yönetici izni istemez, Başlat menüsüne eklenir.

**Güncelleme:** Buğu yeni sürümü kendisi indirir, ada haber verir. Tıklarsan hemen, tıklamazsan sonraki açılışta geçer;
ayarların silinmez. İstemezsen: Ayarlar > Windows > **Kendini güncelle**. (v0.1.0 bunu bilmez: kurulumu bir kez elle çalıştır.)

**Kaldırma:** Windows Ayarlar > Uygulamalar > **Buğu** > Kaldır. Ayarların ve notların istersen kalır.

**Görev çubuğu geri gelmezse:** `gorev-cubugunu-geri-getir.bat` dosyasına çift tıkla.

## Kısayollar

| Tuş | İş |
| --- | --- |
| Win | Başlat menüsü |
| Win + A | Hızlı ayarlar |
| Win + S ya da Ctrl + Boşluk | Hızlı arama |
| Win + V | Pano geçmişi |
| Ctrl + Shift + Boşluk | Görev yöneticisi |
| Win + Ctrl + Y | Ekrandaki yazıyı kopyala |
| Win + Alt + A | Ekrandan yer seç, yapay zekaya sor |
| Win + Alt + C | Ekrandan renk al |
| Win + Ctrl + T | Pencereyi hep üstte tut / bırak |
| Alt + sürükle | Pencereyi neresinden tutarsan oradan taşı |
| Ctrl + Alt + Shift + Q | Buğu'yu kapat |

Çoğu ayar dosyasından değişir. Win tuşları Windows'ta kalsın istersen: Ayarlar > Windows > Windows tuşları Buğu'da.

## İnternet ve gizlilik

Kendiliğinden yaptığı tek bağlantı güncelleme içindir: birkaç saatte bir GitHub'a "yeni sürüm var mı" diye sorar,
sana ait bir bilgi göndermez. Onu da kapatır, aşağıdakileri kullanmazsan internete hiç bağlanmaz.

| Ne kullanırsan | Nereye ne gider |
| --- | --- |
| Hava durumu | Open-Meteo'ya şehrin adı ve konumu |
| Şarkı sözleri | lrclib.net'e şarkının adı, sanatçısı ve süresi |
| Arka plan galerisi | wallhaven.cc'ye yazdığın arama |
| Yapay zeka | Seçtiğin servise yalnızca yolladığın soru ve seçtiğin ekran parçası |

Yapay zeka anahtarın Windows'un şifrelemesiyle saklanır. Pano geçmişi yalnızca bellektedir, diske yazılmaz.
Camın okuduğu ekran görüntüsü de bellekten çıkmaz.

## Koddan derleme

[Rust](https://rustup.rs) ve Visual Studio C++ derleme araçları gerekir.

```powershell
git clone https://github.com/akemi1tr/bugu.git
cd bugu
cargo build --release
```

Program `target\release\bugu.exe` olur. Testler: `cargo test`

| Yer | İş |
| --- | --- |
| `src/ui` | Görünen parçalar: dock, üst bar, ada, paneller, widget'lar |
| `src/win` | Windows ile konuşan kısım |
| `src/gfx.rs`, `src/text.rs` | Cam, çizim ve yazı |
| `src/config.rs` | Ayar dosyası |
| `src/scene.rs` | Kodla çizilen arka planlar |
| `src/preview.rs` | Örnek verilerle resim üretir; bu sayfadaki görseller oradan |

## Teşekkür

Yazı tipi Urbanist (OFL). Simgeler Buğu'nun kendi çizimi: [`assets/icons`](assets/icons). Kullanılan
kütüphanelerin lisansları [`lisanslar`](lisanslar) klasöründe.
Camın kırılma hesabı [Kyant/AndroidLiquidGlass](https://github.com/Kyant0/AndroidLiquidGlass) ve
[shuding/liquid-glass](https://github.com/shuding/liquid-glass), cin lambası efekti
[Ciechan/BCGenieEffect](https://github.com/Ciechan/BCGenieEffect) ve
[crafter-station/Muelle](https://github.com/crafter-station/Muelle) incelenerek yazıldı.
Hava durumu verisi Open-Meteo.com (CC BY 4.0), şarkı sözleri lrclib.net.
