<p align="center"><img src="logo/banner.png" alt="IP Scanner" width="100%"></p>

<p align="center">
  <strong>آی‌پی‌هایی را پیدا کن که واقعاً از روی شبکه‌ی خودت کار می‌کنند.</strong><br>
  یک موتور اسکن؛ سه تجربه: اپلیکیشن گرافیکی، نصب‌کننده‌ی تک‌فایلی و نسخه‌ی خط فرمان.
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="https://github.com/Parsatech0/ip-scanner/releases/latest">دانلود</a> ·
  <a href="https://github.com/Parsatech0/ip-scanner/issues">گزارش مشکل</a>
</p>

<p align="center">
  <a href="https://github.com/Parsatech0/ip-scanner/stargazers"><img alt="GitHub Stars" src="https://img.shields.io/github/stars/Parsatech0/ip-scanner?style=flat-square&logo=github&color=f5c542"></a>
  <a href="https://github.com/Parsatech0/ip-scanner/releases"><img alt="Total Downloads" src="https://img.shields.io/github/downloads/Parsatech0/ip-scanner/total?style=flat-square&logo=github&color=25b99a"></a>
  <a href="https://github.com/Parsatech0/ip-scanner/forks"><img alt="GitHub Forks" src="https://img.shields.io/github/forks/Parsatech0/ip-scanner?style=flat-square&logo=github&color=5f76e8"></a>
  <a href="https://github.com/Parsatech0/ip-scanner/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/Parsatech0/ip-scanner?style=flat-square"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-5f76e8?style=flat-square"></a>
</p>

---

IP Scanner یک ابزار ویندوزی نوشته‌شده با Rust برای پیدا کردن **آی‌پی‌های تمیز / سفید** است؛ یعنی آدرس‌هایی که روی شبکه‌های فیلترشده، محدودشده یا در شرایط اینترنت ملی همچنان در دسترس می‌مانند. این ابزار به DNS اعتماد نمی‌کند: **مستقیماً به خود IP وصل می‌شود** و تست‌های واقعی TCP، TLS (با SNI دلخواه) و HTTPS را اجرا می‌کند. بنابراین مسمومیت DNS یا خرابی ریزالور نمی‌تواند آدرس سالم را از نتیجه پنهان کند.

نتیجه، لیستی رتبه‌بندی‌شده از سریع‌ترین آی‌پی‌هاست که دقیقاً همان probe انتخابی تو را از **همین کامپیوتر و همین شبکه** با موفقیت پاس کرده‌اند. همین موتور، هم اپلیکیشن گرافیکی، هم نصب‌کننده‌ی تک‌فایلی و هم نسخه‌ی خط فرمان را اجرا می‌کند.

## چه چیزی آن را کاربردی می‌کند

| قابلیت | چه چیزی به تو می‌دهد |
|---|---|
| **اتصال مستقیم به IP** | بدون هیچ lookup دی‌ان‌اس؛ SNI و `Host` دستی تنظیم می‌شوند، پس DNS Poisoning روی نتیجه اثری ندارد |
| **سه عمق تست** | `tcp` (فقط پاسخ‌دهی)، `tls` (دست‌دادن TLS با SNI و بررسی گواهی) یا `http` (درخواست کامل HTTPS و بررسی پاسخ) |
| **قوانین موفقیت دلخواه** | پریست‌های Cloudflare و Google، یا هر دامنه‌ای با SNI، `Host`، مسیر و متن مورد انتظار خودت |
| **واقعیت شبکه‌ی تو** | هر نتیجه از روی اتصال خودت اندازه‌گیری می‌شود؛ پس اپراتور، منطقه و موج فعلی فیلترینگ را منعکس می‌کند |
| **اپ گرافیکی بومی** | رابط تیره‌ی کارتی با پیشرفت زنده، کارت‌های آماری، تفکیک خطاها، تأخیر رنگی و خروجی تک‌کلیکی |
| **نصب‌کننده‌ی حرفه‌ای** | نصب برای کاربر جاری در `%LOCALAPPDATA%\Programs\IP Scanner`، میانبر Start Menu / Desktop، ثبت در Apps و حذف کامل |
| **خط فرمان اسکریپت‌پذیر** | نمونه‌گیری تصادفی یا ترتیبی، رنج‌های CIDR، چند پورت هم‌زمان و خروجی TXT / JSON برای اتوماسیون |

## کدام نسخه را انتخاب کنم؟

| رابط | پلتفرم | مناسب برای |
|---|---|---|
| **دسکتاپ (GUI)** | Windows 10/11 x64 | اسکن نقطه‌وکلیکی، جدول نتایج زنده، کپی یا ذخیره‌ی آی‌پی‌های برنده |
| **نصب‌کننده** | Windows 10/11 x64 | نصب تک‌کلیکی با میانبر، بدون دسترسی Administrator و ثبت حذف در تنظیمات |
| **خط فرمان (CLI)** | Windows x64 | اتوماسیون، فایل‌های بچ، اسکن رنج‌های بزرگ و خروجی JSON برای ابزارهای دیگر |

## یک probe چطور کار می‌کند؟

```mermaid
flowchart LR
    A["هدف‌ها: IP / CIDR / فایل"] --> B["انتخاب IP: تصادفی یا ترتیبی"]
    B --> C["اتصال TCP به ip:port"]
    C --> D["دست‌دادن TLS با SNI + بررسی گواهی"]
    D --> E["درخواست HTTPS GET با Host و مسیر مشخص"]
    E --> F{"پاسخ 2xx / 3xx و متن مورد انتظار؟"}
    F -- بله --> G["آی‌پی تمیز: مرتب‌شده بر اساس تأخیر"]
    F -- خیر --> H["رد شد: ثبت علت در هر مرحله"]
```

هر `IP:PORT` تا سه مرحله‌ی واقعی را طی می‌کند:

1. **اتصال TCP** — آیا پورت باز است و چقدر سریع جواب می‌دهد؟
2. **دست‌دادن TLS** — آیا TLS با SNI تنظیم‌شده برقرار می‌شود و گواهی برای آن نام معتبر است؟
3. **درخواست HTTPS** — یک `GET` با هدر `Host` و مسیر انتخابی؛ پاسخ باید `2xx` یا `3xx` باشد (صفحات مسدودسازی مثل `403` / `451` رد می‌شوند) و در صورت تعیین `--expect`، آن متن هم در بدنه باشد (مثلاً `colo=` برای Cloudflare).

## امکانات اصلی

### موتور تست

- اتصال مستقیم به هر IP؛ بدون هیچ lookup دی‌ان‌اس در طول اسکن.
- اعتبارسنجی گواهی و نام دامنه با `rustls` و `webpki-roots`.
- حالت‌های probe: `http` (TCP + TLS + HTTPS + بررسی محتوا)، `tls` (TCP + TLS با SNI)، `tcp` (فقط باز بودن پورت).
- پریست‌ها: **Cloudflare** (`www.cloudflare.com`، `/cdn-cgi/trace`، الزام وجود `colo=`)، **Google** (`www.google.com`، `/generate_204`)، **Custom** (دامنه‌ی خودت).
- بازنویسی هر بخش: `--sni`، `--host`، `--path`، `--expect`، `--no-expect`.
- اسکن چند پورتی (`443,2053,8443`) با concurrency و timeout قابل تنظیم برای هر مرحله.
- نمونه‌گیری تصادفی و **متمایز** از رنج‌ها یا اسکن کامل ترتیبی؛ رنج‌های بزرگ به‌جای باز شدن در حافظه، نمونه‌گیری می‌شوند.
- ثبت علت شکست به تفکیک مرحله: TCP، TLS، HTTP، وضعیت مسدود و نبود متن مورد انتظار.

### اپلیکیشن دسکتاپ

- کادر ورودی IP / CIDR (با کاما، فاصله یا خط جدید، کامنت با `#`) به‌همراه دکمه‌های **Cloudflare ranges** و **Load file…**.
- انتخابگرهای قرصی (Segmented) برای پریست و حالت، و فیلدهای SNI، Host، Path و متن مورد انتظار.
- گزینه‌های پورت‌ها، concurrency (۱ تا ۲۵۶)، timeout، نمونه‌گیری تصادفی و محدودیت تعداد IP.
- نوار پیشرفت زنده، کارت‌های آماری **Working / Failed / Speed / Elapsed** و تفکیک خطاها بر اساس مرحله.
- جدول نتایج با تأخیر رنگی، برچسب وضعیت HTTP و چیپ‌های `colo` / `server` (سریع‌ترین اول).
- دکمه‌ی **Start / Stop** همیشه در هدر؛ نتایج پیدا‌شده قبل از توقف حفظ می‌شوند.
- **Copy all**، **Save TXT** (هر خط `ip:port`، سریع‌ترین اول) و **Save JSON** (جزئیات کامل هر IP).
- تم تیره‌ی اختصاصی با فونت‌های Segoe UI / Consolas و انیمیشن رادار در حالت خالی.

### نصب‌کننده

- فایل `.exe` تک‌فایلی و خودکفا که اپ گرافیکی را داخل خود دارد.
- نصب برای کاربر جاری (بدون درخواست Administrator) در `%LOCALAPPDATA%\Programs\IP Scanner`.
- ساخت میانبر Start Menu و در صورت انتخاب Desktop، و ثبت در **Settings → Apps**.
- حذف کامل پوشه‌ی برنامه، میانبرها و ورودی رجیستری.
- سوییچ‌های خط فرمان: `--silent`، `--dir <path>`، `--no-shortcuts`، `--no-registry`، `--no-launch`، `--uninstall`.

## دانلود نسخه‌ی 1.0.0

فایل مورد نیازت را از [GitHub Releases](https://github.com/Parsatech0/ip-scanner/releases/latest) دانلود کن. ورک‌فلو نسخه‌ی `v1.0.0` همه‌چیز را روی یک رانر تمیز ویندوز می‌سازد و پکیج‌ها را به‌همراه `SHA256SUMS.txt` منتشر می‌کند.

### اپلیکیشن دسکتاپ

| بسته | نام فایل در Release | توضیح |
|---|---|---|
| **نصب‌کننده** | `IPScanner-1.0.0-installer-windows-x64.exe` | پیشنهادی؛ برنامه، میانبرها و ورودی حذف را نصب می‌کند |
| زیپ GUI | `IPScanner-1.0.0-gui-windows-x64.zip` | پوشه‌ی همراه با `IP Scanner.exe` و مستندات |
| بسته‌ی پرتابل | `IPScanner-1.0.0-portable-windows-x64.zip` | GUI + CLI + فایل‌های رنج Cloudflare در یک پوشه |

### خط فرمان (CLI)

| پلتفرم | نام فایل در Release |
|---|---|
| Windows x64 | `IPScanner-1.0.0-cli-windows-x64.exe` |

### هش فایل‌ها (Checksums)

| فایل | محتوا |
|---|---|
| `SHA256SUMS.txt` | هش SHA-256 تمام فایل‌های Release |

بررسی دانلود در PowerShell:

```powershell
Get-FileHash .\IPScanner-1.0.0-installer-windows-x64.exe -Algorithm SHA256
```

> **نکته‌ی SmartScreen:** فایل‌ها گواهی دیجیتال (Code Signing) ندارند، پس ویندوز ممکن است پیام *"Windows protected your PC"* را نشان دهد. روی **More info → Run anyway** بزن. برای یک بیلد متن‌باز امضانشده این رفتار طبیعی است.

## شروع سریع

### اپلیکیشن دسکتاپ (پیشنهادی)

1. فایل `IPScanner-1.0.0-installer-windows-x64.exe` را اجرا کن، **Install** را بزن و **IP Scanner** را از Start Menu باز کن (یا مستقیم `IP Scanner.exe` را اجرا کن — نصب اجباری نیست).
2. پریست **Cloudflare** را نگه دار یا **Google** / **Custom domain** را انتخاب کن.
3. حالت تست را انتخاب کن: برای بررسی کامل **HTTP** را بگذار، یا روی شبکه‌ی فیلترشده / اینترنت ملی از **TLS** یا **TCP** استفاده کن.
4. در صورت نیاز پورت‌ها، concurrency، timeout، نمونه‌گیری تصادفی و محدودیت تعداد IP را تنظیم کن.
5. دکمه‌ی **Start scan** در هدر را بزن. آی‌پی‌های موفق همان لحظه در جدول (سریع‌ترین اول) ظاهر می‌شوند.
6. با **Copy all**، **Save TXT** یا **Save JSON** خروجی بگیر.

### خط فرمان

```powershell
# ۱) آی‌پی‌های تمیز کلادفلر: نمونه‌گیری تصادفی از رنج‌های رسمی
.\IPScanner-1.0.0-cli-windows-x64.exe --file ranges\cloudflare-v4.txt --random --limit 1000 --output clean-ips.txt

# ۲) اسکن کامل ترتیبی یک /24
.\IPScanner-1.0.0-cli-windows-x64.exe --cidr 104.16.0.0/24

# ۳) چند رنج و چند پورت هم‌زمان
.\IPScanner-1.0.0-cli-windows-x64.exe --cidr 104.16.0.0/24,172.64.0.0/24 --ports 443,2053,8443 --concurrency 96

# ۴) دامنه‌ی خودت پشت کلادفلر
.\IPScanner-1.0.0-cli-windows-x64.exe --cidr 104.16.0.0/13 --random --limit 500 --preset generic --sni vpn.example.com

# ۵) اینترنت ملی / فیلترینگ شدید: فقط بررسی پاسخ‌دهی
.\IPScanner-1.0.0-cli-windows-x64.exe --cidr 1.1.1.1,8.8.8.8 --mode tcp

# ۶) خروجی کامل JSON برای پردازش بیشتر
.\IPScanner-1.0.0-cli-windows-x64.exe --file ranges\cloudflare-v4.txt --random --limit 2000 --output results.json
```

> پوشه‌ی `ranges\` را کنار فایل اجرایی CLI نگه دار یا مسیر کامل بده.

نمونه‌ی خروجی:

```text
[OK] 104.16.132.229:443  total=58ms  tcp=12ms  tls=30ms  http=16ms  status=200  colo=FRA  server=cloudflare
...
Scan finished
  probes   : 1,000 scanned  |  37 ok  |  963 failed
  failures : tcp=310  tls=410  http=120  status=95  expect=28
  elapsed  : 41.2s  (24 probes/s)
```

### گزینه‌های CLI

| گزینه | پیش‌فرض | توضیح |
|---|---|---|
| `--cidr <IP/CIDR>` | — | آی‌پی یا رنج؛ قابل تکرار و با کاما جدا می‌شود: `104.16.0.0/24,1.2.3.4` |
| `-f, --file <FILE>` | — | فایل متنی با هر خط یک IP یا CIDR؛ کامنت با `#` و BOM مجاز است |
| `--preset <cloudflare\|google\|generic>` | `cloudflare` | پریست probe |
| `--sni <DOMAIN>` | از پریست | مقدار SNI در TLS و `Host` پیش‌فرض |
| `--host <HOST>` | همان SNI | هدر `Host` در درخواست HTTP |
| `--path <PATH>` | از پریست | مسیر درخواست HTTP (باید با `/` شروع شود) |
| `--expect <TEXT>` | از پریست | متنی که باید در بدنه‌ی پاسخ باشد (روی پریست اولویت دارد) |
| `--no-expect` | خاموش | غیرفعال کردن شرط متن؛ هر پاسخ `2xx`/`3xx` پذیرفته می‌شود |
| `--mode <tcp\|tls\|http>` | `http` | عمق تست |
| `--ports <LIST>` | `443` | پورت‌ها با کاما: `443,2053,8443` |
| `--concurrency <N>` | `64` | تعداد probe هم‌زمان |
| `--timeout-ms <MS>` | `3000` | مهلت هر مرحله (TCP / TLS / HTTP) |
| `--limit <N>` | — | حداکثر تعداد IP برای اسکن (در حالت تصادفی بدون limit، پیش‌فرض ۱۰۰۰) |
| `--random` | خاموش | انتخاب آی‌پی‌های تصادفی و **متمایز** از رنج‌ها به‌جای اسکن ترتیبی |
| `-o, --output <FILE>` | — | ذخیره‌ی نتایج موفق (`.json` = جزئیات کامل، بقیه = هر خط `ip:port`) |
| `-v, --verbose` | خاموش | چاپ آی‌پی‌های ناموفق همراه با علت خطا |
| `--no-progress` | خاموش | حذف نوار پیشرفت (مناسب لاگ گرفتن یا اجرای خودکار) |

> **نکته‌ی PowerShell 5:** آرگومان خالی مثل `--expect ""` ممکن است حذف شود؛ به‌جای آن از `--no-expect` استفاده کن.

## سناریوی اینترنت ملی و «آی‌پی سفید»

در اینترنت ملی یا موج‌های فیلترینگ شدید، بخش زیادی از اینترنت جهانی قطع است و فقط برخی آی‌پی‌ها، پورت‌ها یا SNIها عبور می‌کنند. این ابزار دقیقاً برای همین شرایط ساخته شده:

1. **روی همان شبکه‌ای که می‌خواهی استفاده کنی اجرا کن** — همان کامپیوتر و همان اپراتور.
2. رنج‌ها یا لیست آی‌پی‌های کاندید را بده (مثلاً رنج‌های CDN).
3. حالت تست را با هدف خودت هماهنگ کن:
   - فقط می‌خواهی بدانی کدام آی‌پی‌ها «زنده» هستند؟ → `--mode tcp`
   - می‌خواهی TLS با SNI خاصی (مثلاً دامنه‌ای در لیست سفید) عبور کند؟ → `--mode tls --sni <domain>`
   - می‌خواهی سرویس واقعی به یک درخواست کامل HTTPS جواب بدهد؟ → `--mode http` با `--sni` / `--host` / `--path` / `--expect` مناسب
4. خروجی را در فایل بریز و آی‌پی‌های موفق را در کلاینت یا کانفیگ خودت استفاده کن.

چون ابزار به DNS وابسته نیست، مسمومیت یا خرابی DNS مانع پیدا کردن آی‌پی‌های سالم نمی‌شود. توجه کن که «تمیز بودن» نسبی است: یک آی‌پی ممکن است برای یک SNI، پورت یا سرویس عبور کند و برای دیگری نه — دقیقاً به همین دلیل `--sni`، `--ports` و `--mode` قابل تنظیم‌اند.

## ساخت از سورس

### پیش‌نیازها

- Windows 10/11 x64
- Rust stable با ابزار MSVC (`rustup default stable-msvc`)
- MSVC Build Tools (بار کاری C++) برای لینک کردن
- بدون Node.js، بدون WebView2 و بدون رانتایم اضافه — رابط گرافیکی کاملاً Rust بومی است (`eframe` / `egui`)

### تست و بیلد

```powershell
cd ip-scanner
cargo test --release
cargo build --release
```

خروجی‌ها: `target\release\ip-scanner.exe` (CLI) و `gui\target\release\ip-scanner.exe` (GUI)، و سپس نصب‌کننده در `gui\target\release\ip-scanner-setup.exe`.

اسکریپت یک‌مرحله‌ای همه‌چیز را می‌سازد و در `dist\` می‌گذارد:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

> اگر Cargo از پشت پروکسی نمی‌تواند به crates.io وصل شود، قبل از بیلد `HTTP_PROXY` / `HTTPS_PROXY` (و در صورت خطای HTTP/2 مقدار `CARGO_HTTP_MULTIPLEXING=false`) را تنظیم کن.

## انتشار خودکار

| ورک‌فلو | وظیفه |
|---|---|
| [`ci.yml`](.github/workflows/ci.yml) | اجرای تست‌ها روی هر push و pull request |
| [`release.yml`](.github/workflows/release.yml) | بیلد CLI، GUI و نصب‌کننده، بسته‌بندی فایل‌های Release، ساخت `SHA256SUMS.txt` و انتشار نسخه‌ی **v1.0.0** |

push کردن تگ دقیق `v1.0.0` ورک‌فلو انتشار را شروع می‌کند. از تب Actions به‌صورت دستی هم قابل اجراست.

## ساختار مخزن

```text
src/                     اسکنر CLI و کتابخانه‌ی مشترک probe
  main.rs                نقطه‌ی ورود CLI، پیشرفت، خلاصه و خروجی
  lib.rs                 خروجی‌های کتابخانه برای CLI و GUI
  input.rs               پارس IP / CIDR / پورت و انتخاب IP
  probe.rs               موتور تست TCP / TLS / HTTP
ranges/                  رنج‌های رسمی IPv4 و IPv6 کلادفلر
gui/                     اپلیکیشن دسکتاپ (egui / eframe) و نصب‌کننده
  src/main.rs            پنجره، تم و ورکر اسکن
  src/bin/setup.rs       نصب‌کننده / حذف‌کننده
  assets/icon.ico        آیکون برنامه و منابع نسخه‌ی ویندوز
logo/                    بنر و لوگوی استفاده‌شده در مستندات
dist/                    فایل‌های اجرایی آماده
build.ps1                بیلد یک‌مرحله‌ای CLI + GUI + نصب‌کننده
.github/workflows/       CI و انتشار خودکار
```

## امنیت و استفاده‌ی مسئولانه

IP Scanner فقط تست‌های استاندارد اتصال TCP، TLS و HTTPS روی آدرس‌هایی که خودت می‌دهی انجام می‌دهد. هیچ اکسپلویت، حمله یا تغییری در سرورها انجام نمی‌دهد. فقط رنج‌ها و سرورهایی را اسکن کن که اجازه‌ی تستشان را داری و قوانین شبکه و منطقه‌ی خودت را رعایت کن. روی خطوط ضعیف concurrency را پایین بیاور تا خودت هم قطعی ایجاد نکنی.

## عیب‌یابی

- **هیچ آی‌پی موفقی پیدا نشد:** timeout را بیشتر کن، پریست / SNI / مسیر دیگری را امتحان کن، هدف‌های بیشتری بده یا concurrency را کمتر کن. زیر فیلترینگ شدید اول با حالت `tls` یا `tcp` بررسی کن که مسیر اصلاً باز است یا نه.
- **آی‌پی‌های کلادفلر برای کلادفلر کار می‌کنند ولی برای سرویس من نه:** دامنه‌ی تو باید پشت کلادفلر باشد و SNI باید همان دامنه باشد — از `--preset generic --sni your-domain.example` (یا پریست Custom domain در GUI) استفاده کن.
- **نتیجه با گذشت زمان عوض می‌شود:** طبیعی است. آی‌پی تمیز به اپراتور، منطقه و شرایط فعلی فیلترینگ بستگی دارد؛ هر چند وقت یک‌بار دوباره اسکن کن.
- **اسکن کند است یا اتصال قطع می‌شود:** concurrency را کمتر کن (مثلاً ۱۶ تا ۳۲) و timeout را بیشتر. از اسکن ترتیبی رنج‌های عظیم روی خط ضعیف پرهیز کن.
- **رنج‌های بزرگ رد می‌شوند:** رنج‌های بزرگ‌تر از سقف حافظه (بیش از ۱٬۰۰۰٬۰۰۰ آی‌پی) نیاز به `--random --limit N` دارند؛ رنج‌های IPv6 کلادفلر بسیار بزرگ‌اند و همیشه باید این‌طور نمونه‌گیری شوند.
- **PowerShell آرگومان `--expect ""` را حذف می‌کند:** از `--no-expect` استفاده کن.
- **SmartScreen جلوی نصب‌کننده را می‌گیرد:** روی **More info → Run anyway** بزن؛ فایل‌ها امضا نشده‌اند.
- **آنتی‌ویروس به نصب‌کننده گیر می‌دهد:** نصب‌کننده‌ی خوداستخراجی نوشته‌شده با Rust است که اپ را داخل خود دارد و میانبر می‌سازد؛ برای نصب‌کننده‌های امضانشده این یک هشدار مثبت کاذب رایج است.

## مشارکت

ایشو و پول‌ریکوئست پذیرفته می‌شود. لطفاً نسخه‌ی برنامه، نسخه‌ی ویندوز، رابط (GUI / CLI / نصب‌کننده)، گزینه‌های دقیق استفاده‌شده و خروجی مرتبط را بنویس — بدون نام میزبان‌های حساس.

## مجوز

IP Scanner تحت [مجوز MIT](LICENSE) منتشر شده است.
