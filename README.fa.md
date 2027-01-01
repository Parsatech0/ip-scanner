<p align="center"><img src="logo/banner.png" alt="IP Scanner" width="100%"></p>

<p align="center">
  <strong>آی‌پی‌هایی را پیدا کن که واقعاً از روی شبکه‌ی خودت کار می‌کنند.</strong><br>
  یک موتور اسکن؛ روی همه‌جا: ویندوز، لینوکس، مک و اندروید — اپ گرافیکی، نصب‌کننده، APK اندروید و نسخه‌ی خط فرمان.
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

IP Scanner یک ابزار چندسکویی نوشته‌شده با Rust برای پیدا کردن **آی‌پی‌های تمیز / سفید** است؛ یعنی آدرس‌هایی که روی شبکه‌های فیلترشده، محدودشده یا در شرایط اینترنت ملی همچنان در دسترس می‌مانند. این ابزار به DNS اعتماد نمی‌کند: **مستقیماً به خود IP وصل می‌شود** و تست‌های واقعی TCP، TLS (با SNI دلخواه) و HTTPS را اجرا می‌کند. بنابراین مسمومیت DNS یا خرابی ریزالور نمی‌تواند آدرس سالم را از نتیجه پنهان کند.

نتیجه، لیستی رتبه‌بندی‌شده از سریع‌ترین آی‌پی‌هاست که دقیقاً همان probe انتخابی تو را از **همین دستگاه و همین شبکه** با موفقیت پاس کرده‌اند. همین موتور، هم اپ گرافیکی دسکتاپ (ویندوز، لینوکس، مک)، هم نصب‌کننده‌ی ویندوز، هم APK اندروید و هم نسخه‌ی خط فرمان را اجرا می‌کند.

## چه چیزی آن را کاربردی می‌کند

| قابلیت | چه چیزی به تو می‌دهد |
|---|---|
| **اتصال مستقیم به IP** | بدون هیچ lookup دی‌ان‌اس؛ SNI و `Host` دستی تنظیم می‌شوند، پس DNS Poisoning روی نتیجه اثری ندارد |
| **سه عمق تست** | `tcp` (فقط پاسخ‌دهی)، `tls` (دست‌دادن TLS با SNI و بررسی گواهی) یا `http` (درخواست کامل HTTPS و بررسی پاسخ) |
| **قوانین موفقیت دلخواه** | پریست‌های Cloudflare و Google، یا هر دامنه‌ای با SNI، `Host`، مسیر و متن مورد انتظار خودت |
| **منبع آی‌پی کشوری** | هر کدام از ۲۳۸ کشور / منطقه را در اپ یا با `--country IR` انتخاب کن؛ رنج‌های واگذارشده‌ی RIR به‌صورت آفلاین داخل برنامه ذخیره شده‌اند — پیش‌فرض IPv4 و در صورت انتخاب IPv6 — و نیازی به دانلود نیست |
| **واقعیت شبکه‌ی تو** | هر نتیجه از روی اتصال خودت اندازه‌گیری می‌شود؛ پس اپراتور، منطقه و موج فعلی فیلترینگ را منعکس می‌کند |
| **اپ گرافیکی بومی** | رابط تیره‌ی کارتی با پیشرفت زنده، کارت‌های آماری، تفکیک خطاها، تأخیر رنگی و خروجی تک‌کلیکی — روی ویندوز، لینوکس و مک |
| **اپ اندروید** | همان رابط به‌صورت APK بومی با چیدمان تک‌ستونی جمع‌وجور، کپی به کلیپ‌بورد و خروجی فایل |
| **نصب‌کننده‌ی حرفه‌ای** | نصب برای کاربر جاری در `%LOCALAPPDATA%\Programs\IP Scanner`، میانبر Start Menu / Desktop، ثبت در Apps و حذف کامل |
| **خط فرمان اسکریپت‌پذیر** | نمونه‌گیری تصادفی یا ترتیبی، رنج‌های CIDR، چند پورت هم‌زمان و خروجی TXT / JSON برای اتوماسیون — روی ویندوز، لینوکس و مک |

## کدام نسخه را انتخاب کنم؟

| رابط | پلتفرم‌ها | مناسب برای |
|---|---|---|
| **دسکتاپ (GUI)** | Windows x64 · Linux x64 · macOS (Intel + Apple Silicon) | اسکن نقطه‌وکلیکی، نتایج زنده، کپی یا ذخیره‌ی آی‌پی‌های برنده |
| **اپ اندروید** | Android 7.0+ (API 24+) · `arm64-v8a` + `armeabi-v7a` | اسکن از روی همان گوشی‌ای که واقعاً از اینترنت فیلترشده استفاده می‌کند |
| **نصب‌کننده‌ی ویندوز** | Windows 10/11 x64 | نصب تک‌کلیکی با میانبر، بدون دسترسی Administrator و ثبت حذف در تنظیمات |
| **خط فرمان (CLI)** | Windows x64 · Linux x64 / arm64 / armv7 · macOS Intel + Apple Silicon | اتوماسیون، اسکریپت، اسکن رنج‌های بزرگ و خروجی JSON برای ابزارهای دیگر |

## یک probe چطور کار می‌کند؟

```mermaid
flowchart LR
    A["هدف‌ها: Cloudflare / کشور / IP / CIDR / فایل"] --> B["انتخاب IP: تصادفی یا ترتیبی"]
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

### منابع آی‌پی

- **Cloudflare** — رنج‌های رسمی IPv4 داخل برنامه (پیش‌فرض؛ همان رفتار نسخه‌های قبلی).
- **Google** — رنج‌های منتخب IPv4 فرانت‌اند گوگل که با `www.google.com/generate_204` تست شده‌اند (۲۶ CIDR، ۷٬۱۶۸ آدرس، اسنپ‌شات 2027-01-01) داخل برنامه جاسازی شده‌اند. در اپ **Google** را انتخاب کن یا در CLI `ip-scanner --preset google --random --limit 500` را بزن — بدون فایل رنج و بدون DNS. فرانت‌اندهای anycast گوگل ممکن است تغییر کنند؛ در صورت نیاز رنج‌های بیشتر را در Custom list اضافه کن.
- **Country (کشور)** — در GUI از بخش **TARGETS → Country** انتخاب کن یا در CLI از `--country IR`، `--country ir,de` یا `--country "South Korea"` استفاده کن. اسکن کشوری به‌طور پیش‌فرض از پیشوندهای **IPv4** آن کشور استفاده می‌کند؛ برای اضافه شدن IPv6 تیک **Include IPv6 ranges** را در اپ بزن یا در CLI سوییچ `--include-ipv6` را بده. پیشوندهایی که پنج RIR منطقه‌ای به هر کشور واگذار کرده‌اند داخل باینری جاسازی شده‌اند (۲۳۸ کشور / منطقه، اسنپ‌شات 2026-12-24، از [ipverse/country-ip-blocks](https://github.com/ipverse/country-ip-blocks) با مجوز CC0-1.0)؛ پس روی ویندوز، لینوکس، مک، اندروید و CLI کاملاً آفلاین کار می‌کند.
- **لیست دلخواه (Custom list)** — هر IP / CIDR / خط `ip:port` را paste یا بارگذاری کن (دکمه‌های **Fill Cloudflare ranges**، **Fill Google ranges** و **Load file…** در اپ موجودند). اپ همین‌طور خلاصه‌ی زنده‌ی پارس (تعداد ورودی، کل IPها، پورت‌های inline و پریست فعال) را نشان می‌دهد و اگر خط `ip:port` داشته باشی و **Ports** روی `443` مانده باشد، پورت خط را خودکار استفاده می‌کند. در CLI می‌شود رنج‌های کشوری را با `--cidr` و `--file` ترکیب کرد؛ در فایل و `--cidr` هم `ip:port` پذیرفته می‌شود و اگر `--ports` نداده باشی، پورت‌های inline استفاده می‌شوند.
- دستور `ip-scanner --list-countries` همه‌ی کشورهای پشتیبانی‌شده را همراه با تعداد پیشوندهای IPv4 / IPv6 چاپ می‌کند.

### موتور تست

- اتصال مستقیم به هر IP؛ بدون هیچ lookup دی‌ان‌اس در طول اسکن.
- اعتبارسنجی گواهی و نام دامنه با `rustls` و `webpki-roots`.
- حالت‌های probe: `http` (TCP + TLS + HTTPS + بررسی محتوا)، `tls` (TCP + TLS با SNI)، `tcp` (فقط باز بودن پورت).
- پریست‌ها: **Cloudflare** (`www.cloudflare.com`، `/cdn-cgi/trace`، الزام وجود `colo=`)، **Google** (`www.google.com`، `/generate_204`)، **Custom** (دامنه‌ی خودت). انتخاب پریست Google در اپ منبع IP را هم خودکار به رنج‌های Google تغییر می‌دهد (و برعکس) تا رنج کلادفلر اشتباهاً با SNI گوگل تست نشود.
- **ورود کانفیگ پروکسی (اختیاری):** لینک اشتراک VLESS / VMess / Trojan، خروجی JSON نوع Xray/V2Ray یا sing-box، یا YAML نوع Clash را بده تا SNI، Host، مسیر، پورت و ترنسپورت (TCP / TLS / WS / Reality) را استخراج کند و بهترین IPها را برای همان کانفیگ پیدا کند. برای WebSocket هندشیک Upgrade فرستاده می‌شود و پاسخ HTTP `101` هم موفق حساب می‌شود.
- بازنویسی هر بخش: `--sni`، `--host`، `--path`، `--expect`، `--no-expect`، `--mode`، `--ports`، `--websocket`.
- اسکن چند پورتی (`443,2053,8443`) با concurrency و timeout قابل تنظیم برای هر مرحله.
- نمونه‌گیری تصادفی و **متمایز** از رنج‌ها یا اسکن کامل ترتیبی؛ رنج‌های بزرگ به‌جای باز شدن در حافظه، نمونه‌گیری می‌شوند.
- ثبت علت شکست به تفکیک مرحله: TCP، TLS، HTTP، وضعیت مسدود و نبود متن مورد انتظار.

### اپلیکیشن دسکتاپ

- یک رابط مشترک با Rust و `egui` / `eframe` (بدون WebView، بدون Electron و بدون رانتایم اضافه) برای ویندوز، لینوکس و مک.
- **انتخابگر منبع آی‌پی** با چهار حالت: **Cloudflare** (رنج‌های رسمی داخلی)، **Google** (رنج‌های داخلی فرانت‌اند گوگل با اتصال خودکار به پریست Google)، **Country** (لیست قابل جست‌وجوی ۲۳۸ کشور / منطقه با رنج‌های IPv4 / IPv6 آفلاین و تیک **Include IPv6 ranges**) و **Custom list** (کادر ورودی IP / CIDR / `ip:port`، دکمه‌های **Fill Cloudflare ranges**، **Fill Google ranges** و **Load file…**، خلاصه‌ی زنده‌ی پارس و هشدار در صورت ناسازگاری پریست با لیست).
- کارت **CONFIG (اختیاری)**: لینک اشتراک / JSON / YAML را paste کن یا فایل را بارگذاری کن و **Parse & apply** را بزن تا SNI، Host، مسیر، پورت، حالت و گزینه‌ی WebSocket خودکار پر شوند.
- انتخابگرهای قرصی (Segmented) برای پریست و حالت، فیلدهای SNI، Host، Path و متن مورد انتظار، و تیک **WebSocket upgrade (accept HTTP 101)**.
- گزینه‌های پورت‌ها، concurrency (۱ تا ۲۵۶)، timeout، نمونه‌گیری تصادفی و محدودیت تعداد IP.
- نوار پیشرفت زنده، کارت‌های آماری **Working / Failed / Speed / Elapsed** و تفکیک خطاها بر اساس مرحله.
- جدول نتایج با تأخیر رنگی، برچسب وضعیت HTTP و چیپ‌های `colo` / `server`؛ در پنجره‌های باریک (و در اندروید) همین نتایج به کارت‌های تک‌ستونی تمیز تبدیل می‌شوند.
- دکمه‌ی **Start / Stop** همیشه در هدر؛ نتایج پیدا‌شده قبل از توقف حفظ می‌شوند.
- **Copy all**، **Save TXT** (هر خط `ip:port`، سریع‌ترین اول) و **Save JSON** (جزئیات کامل هر IP).
- تم تیره‌ی اختصاصی با فونت‌های بومی هر سیستم‌عامل و انیمیشن رادار در حالت خالی.

### اپلیکیشن اندروید

- APK بومی از همان لایه‌ی رابط مشترک Rust (`glow` + پشتیبانی صفحه‌کلید نرم)، بدون مرورگر یا WebView.
- همیشه از چیدمان جمع‌وجور تک‌ستونی استفاده می‌کند و از نوارهای سیستمی فاصله می‌گیرد.
- **Copy all** از طریق JNI نتیجه را در کلیپ‌بورد سیستم اندروید می‌گذارد.
- **Save TXT** / **Save JSON** نتایج را در پوشه‌ی ذخیره‌سازی اپ (`Android/data/com.parsatech0.ipscanner/files/`) می‌نویسند؛ پس به مجوز حافظه نیازی نیست.
- **منبع آی‌پی کشوری**، رنج‌های Google، پارس لیست دلخواه و کارت ورود کانفیگ روی اندروید هم آفلاین کار می‌کنند — رنج‌های همراه داخل خود APK کامپایل شده‌اند و نیازی به دانلود نیست (اسکن کشوری به‌طور پیش‌فرض IPv4 است).
- برای دو معماری `arm64-v8a` (گوشی‌های مدرن) و `armeabi-v7a` (دستگاه‌های قدیمی‌تر) ساخته می‌شود؛ APK یونیورسال هر دو را دارد.

### نصب‌کننده (ویندوز)

- فایل `.exe` تک‌فایلی و خودکفا که اپ گرافیکی را داخل خود دارد.
- نصب برای کاربر جاری (بدون درخواست Administrator) در `%LOCALAPPDATA%\Programs\IP Scanner`.
- ساخت میانبر Start Menu و در صورت انتخاب Desktop، و ثبت در **Settings → Apps**.
- حذف کامل پوشه‌ی برنامه، میانبرها و ورودی رجیستری.
- سوییچ‌های خط فرمان: `--silent`، `--dir <path>`، `--no-shortcuts`، `--no-registry`، `--no-launch`، `--uninstall`.

## دانلود نسخه‌ی 1.3.0

فایل مورد نیازت را از [GitHub Releases](https://github.com/Parsatech0/ip-scanner/releases/latest) دانلود کن. ورک‌فلو نسخه‌ی `v1.3.0` همه‌ی پلتفرم‌ها را روی رانرهای تمیز GitHub Actions دوباره می‌سازد و پکیج‌ها را به‌همراه `SHA256SUMS.txt` منتشر می‌کند.

### ویندوز

| بسته | نام فایل در Release | توضیح |
|---|---|---|
| **نصب‌کننده** | `IPScanner-1.3.0-installer-windows-x64.exe` | پیشنهادی برای دسکتاپ؛ برنامه، میانبرها و ورودی حذف را نصب می‌کند |
| زیپ GUI | `IPScanner-1.3.0-gui-windows-x64.zip` | پوشه‌ی همراه با `IP Scanner.exe` و مستندات |
| بسته‌ی پرتابل | `IPScanner-1.3.0-portable-windows-x64.zip` | GUI + CLI + فایل‌های رنج Cloudflare در یک پوشه |
| CLI | `IPScanner-1.3.0-cli-windows-x64.exe` | اسکنر خط فرمان مستقل |

### لینوکس

| بسته | نام فایل در Release | توضیح |
|---|---|---|
| CLI x64 | `IPScanner-1.3.0-cli-linux-x64` | بیلد glibc برای توزیع‌های مدرن x86_64 |
| CLI arm64 | `IPScanner-1.3.0-cli-linux-arm64` | برای سرورهای ARM64، رزبری‌پای ۶۴بیتی و بردهای ARM64 |
| CLI armv7 | `IPScanner-1.3.0-cli-linux-armv7` | برای بردهای ۳۲بیتی ARM |
| GUI x64 | `IPScanner-1.3.0-gui-linux-x64.tar.gz` | پوشه‌ی پرتابل شامل `ip-scanner`، مستندات و `ranges/` |

### مک

| بسته | نام فایل در Release | توضیح |
|---|---|---|
| CLI Intel | `IPScanner-1.3.0-cli-macos-intel` | برای مک‌های Intel (x86_64) |
| CLI Apple Silicon | `IPScanner-1.3.0-cli-macos-apple-silicon` | برای مک‌های M1 / M2 / M3 / M4 (arm64) |
| GUI Intel | `IPScanner-1.3.0-gui-macos-intel.zip` | زیپ شامل `IP Scanner.app` (امضای ad-hoc) |
| GUI Apple Silicon | `IPScanner-1.3.0-gui-macos-apple-silicon.zip` | زیپ شامل `IP Scanner.app` (امضای ad-hoc) |

### اندروید

| بسته | نام فایل در Release | توضیح |
|---|---|---|
| **APK یونیورسال** | `IPScanner-1.3.0-android-universal.apk` | پیشنهادی — هر دو معماری ARM را دارد |
| APK arm64-v8a | `IPScanner-1.3.0-android-arm64-v8a.apk` | دانلود سبک‌تر برای گوشی‌های ۶۴بیتی مدرن |
| APK armeabi-v7a | `IPScanner-1.3.0-android-armeabi-v7a.apk` | برای دستگاه‌های ۳۲بیتی قدیمی‌تر اندروید |

### هش فایل‌ها (Checksums)

| فایل | محتوا |
|---|---|
| `SHA256SUMS.txt` | هش SHA-256 تمام فایل‌های Release |

بررسی دانلود در PowerShell، شل لینوکس/مک، یا روی اندروید با `sha256sum` در Termux:

```powershell
# Windows PowerShell
Get-FileHash .\IPScanner-1.3.0-installer-windows-x64.exe -Algorithm SHA256
```

```bash
# Linux / macOS
sha256sum -c SHA256SUMS.txt --ignore-missing
```

> **نکته‌ی SmartScreen ویندوز:** فایل‌ها گواهی دیجیتال (Code Signing) ندارند، پس ویندوز ممکن است پیام *"Windows protected your PC"* را نشان دهد. روی **More info → Run anyway** بزن. برای یک بیلد متن‌باز امضانشده این رفتار طبیعی است.
>
> **نکته‌ی Gatekeeper مک:** اپ امضای ad-hoc دارد و notarize نشده. اگر مک اولین اجرا را بلاک کرد، روی اپ راست‌کلیک کن و **Open** را بزن، یا دستور `xattr -dr com.apple.quarantine "IP Scanner.app"` را اجرا کن.
>
> **نکته‌ی امضای اندروید:** APKها به‌صورت خودکار توسط CI امضا می‌شوند. اگر سکرت‌های اختیاری مخزن (`ANDROID_KEYSTORE_BASE64` و `ANDROID_KEYSTORE_PASSWORD`) تنظیم نشده باشند، CI با یک کلید موقت امضا می‌کند؛ در این حالت ممکن است لازم باشد نسخه‌ی قبلی را قبل از نصب نسخه‌ی جدید حذف کنی.

## شروع سریع

### اپ دسکتاپ ویندوز (پیشنهادی)

1. فایل `IPScanner-1.3.0-installer-windows-x64.exe` را اجرا کن، **Install** را بزن و **IP Scanner** را از Start Menu باز کن (یا مستقیم `IP Scanner.exe` را اجرا کن — نصب اجباری نیست).
2. در بخش **TARGETS** منبع آی‌پی را انتخاب کن: **Cloudflare**، **Google**، **Country** (کشور را جست‌وجو و انتخاب کن؛ پیش‌فرض IPv4 است و برای اضافه شدن IPv6 تیک **Include IPv6 ranges** را بزن) یا **Custom list**.
3. پریست **Cloudflare** را نگه دار یا **Google** / **Custom domain** را انتخاب کن. با انتخاب Google، رنج‌های Google خودکار انتخاب می‌شوند؛ اگر Custom list با IPهای خودت داری، SNI / Host / path مناسب را وارد کن.
4. اختیاری: در کارت **CONFIG** کانفیگ پروکسی را paste یا بارگذاری کن و **Parse & apply** را بزن تا تنظیمات probe برای همان کانفیگ پر شوند (به‌طور پیش‌فرض رنج‌های Cloudflare اسکن می‌شوند).
5. حالت تست را انتخاب کن: برای بررسی کامل **HTTP** را بگذار، یا روی شبکه‌ی فیلترشده / اینترنت ملی از **TLS** یا **TCP** استفاده کن.
6. در صورت نیاز پورت‌ها، concurrency، timeout، نمونه‌گیری تصادفی و محدودیت تعداد IP را تنظیم کن.
7. دکمه‌ی **Start scan** در هدر را بزن. آی‌پی‌های موفق همان لحظه در نتایج (سریع‌ترین اول) ظاهر می‌شوند.
8. با **Copy all**، **Save TXT** یا **Save JSON** خروجی بگیر.

### اپ دسکتاپ لینوکس

کتابخانه‌های رایج دسکتاپ را یک‌بار نصب کن، بعد فایل اجرایی داخل پوشه‌ی استخراج‌شده را اجرا کن:

```bash
# Debian / Ubuntu
sudo apt-get install -y libgl1 libegl1 libxkbcommon0 libx11-6 libwayland-client0 libglib2.0-0

# Fedora
sudo dnf install -y mesa-libGL mesa-libEGL libxkbcommon libX11 wayland-libs-client glib2

tar -xzf IPScanner-1.3.0-gui-linux-x64.tar.gz
cd IPScanner-1.3.0-gui-linux-x64
chmod +x ip-scanner
./ip-scanner
```

دکمه‌های `Save TXT` / `Save JSON` از دیالوگ فایل سیستم و XDG Desktop Portal استفاده می‌کنند (`xdg-desktop-portal` و یک backend مثل `xdg-desktop-portal-gtk`). در وین‌دومنیجرهای مینیمال این‌ها را نصب کن یا از `--output` در CLI استفاده کن.

### اپ دسکتاپ مک

```bash
# زیپ متناسب با مک خودت را انتخاب کن
unzip IPScanner-1.3.0-gui-macos-apple-silicon.zip
cd IPScanner-1.3.0-gui-macos-apple-silicon   # یا ...-gui-macos-intel
xattr -dr com.apple.quarantine "IP Scanner.app"
open "IP Scanner.app"
```

می‌توانی `IP Scanner.app` را به `/Applications` کپی کنی. اگر ترمینال را ترجیح می‌دهی، فایل‌های CLI بعد از `chmod +x` و حذف صفت quarantine (`xattr -d com.apple.quarantine IPScanner-1.3.0-cli-macos-apple-silicon`) مستقیم اجرا می‌شوند.

### اپ اندروید

1. فایل `IPScanner-1.3.0-android-universal.apk` (یا APK مخصوص معماری گوشی‌ات) را روی دستگاه دانلود کن.
2. با فایل‌منیجر بازش کن و در صورت درخواست، **Install unknown apps** را برای آن فایل‌منیجر یا مرورگر فعال کن.
3. **IP Scanner** را از لیست اپ‌ها باز کن، منبع آی‌پی (**Cloudflare**، **Google**، **Country** یا **Custom list**)، پریست و حالت تست را انتخاب کن و **Start scan** را بزن. می‌توانی قبل از اسکن کانفیگ پروکسی را هم در **CONFIG** paste و اعمال کنی.
4. با **Copy all** نتیجه را در کلیپ‌بورد بگیر، یا با **Save TXT** / **Save JSON** ذخیره کن و فایل‌ها را از `Android/data/com.parsatech0.ipscanner/files/` بردار (مثلاً با اپ Files یا `adb pull`).

### خط فرمان

از نام فایل اجرایی مناسب پلتفرم خودت استفاده کن (در ویندوز `.exe` و در لینوکس/مک بدون پسوند):

```bash
# ۱) آی‌پی‌های تمیز یک کشور: رنج‌های آفلاین همراه برنامه (ایران، ۱۰۰۰ نمونه‌ی تصادفی)
./IPScanner-1.3.0-cli-linux-x64 --country IR --random --limit 1000 --output clean-ips.txt

# ۲) چند کشور با کد یا نام
./IPScanner-1.3.0-cli-linux-x64 --country ir,de --random --limit 500 --ports 443,2053

# ۳) نمایش لیست همه‌ی کشورهای همراه با تعداد پیشوندها
./IPScanner-1.3.0-cli-linux-x64 --list-countries

# ۴) آی‌پی‌های تمیز کلادفلر: رنج‌های رسمی داخلی
./IPScanner-1.3.0-cli-linux-x64 --preset cloudflare --random --limit 1000 --output clean-ips.txt

# ۵) آی‌پی‌های تمیز گوگل: رنج‌های داخلی فرانت‌اند گوگل
./IPScanner-1.3.0-cli-linux-x64 --preset google --random --limit 500 --output clean-google.txt

# ۶) بهترین آی‌پی‌ها برای یک کانفیگ پروکسی (لینک VLESS / VMess / Trojan، JSON یا YAML)
./IPScanner-1.3.0-cli-linux-x64 --config my-config.txt --random --limit 1000 --output clean-ips.txt

# ۷) اسکن لیست ذخیره‌شده‌ی ip:port (پورت‌های inline خودکار استفاده می‌شوند)
./IPScanner-1.3.0-cli-linux-x64 --preset cloudflare --file clean-ips.txt --limit 50

# ۸) اسکن کامل ترتیبی یک /24
./IPScanner-1.3.0-cli-linux-x64 --cidr 104.16.0.0/24

# ۹) چند رنج و چند پورت هم‌زمان (رنج کشوری را می‌توان با --cidr / --file ترکیب کرد)
./IPScanner-1.3.0-cli-linux-x64 --country IR --cidr 104.16.0.0/24 --ports 443,2053,8443 --concurrency 96

# ۱۰) دامنه‌ی خودت پشت کلادفلر
./IPScanner-1.3.0-cli-linux-x64 --country DE --random --limit 500 --preset generic --sni vpn.example.com

# ۱۱) اینترنت ملی / فیلترینگ شدید: فقط بررسی پاسخ‌دهی
./IPScanner-1.3.0-cli-linux-x64 --cidr 1.1.1.1,8.8.8.8 --mode tcp

# ۱۲) خروجی کامل JSON برای پردازش بیشتر
./IPScanner-1.3.0-cli-linux-x64 --preset cloudflare --random --limit 2000 --output results.json
```

در ویندوز به‌جای آن از `.\IPScanner-1.3.0-cli-windows-x64.exe` استفاده کن. در لینوکس/مک یک‌بار `chmod +x` روی فایل CLI بزن و در مک صفت quarantine را حذف کن.

> پوشه‌ی `ranges/` فایل‌های رنج اضافی (`cloudflare-v4.txt`، `cloudflare-v6.txt`، `google-v4.txt`) را دارد و می‌توانی با `--file` بدهی. رنج‌های IPv4 کلادفلر و گوگل داخل خود باینری هم هستند.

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
| `--country <COUNTRY>` | — | اسکن رنج‌های IPv4 همراهِ یک یا چند کشور (کد ISO یا نام؛ قابل تکرار و با کاما جدا می‌شود): `IR`، `ir,de`، `"South Korea"`. با `--cidr` / `--file` ترکیب می‌شود |
| `--include-ipv6` | خاموش | اضافه شدن پیشوندهای IPv6 برای `--country` (اسکن کشوری به‌طور پیش‌فرض فقط IPv4 است) |
| `--list-countries` | — | چاپ همه‌ی کشورهای همراه با تعداد پیشوندهای IPv4 / IPv6 و خروج |
| `--config <FILE_OR_TEXT>` | — | پارس لینک VLESS / VMess / Trojan، JSON نوع Xray/V2Ray/sing-box یا YAML نوع Clash؛ SNI / Host / path / پورت / حالت را پر می‌کند و اگر هدف دیگری ندهی رنج‌های داخلی Cloudflare را اسکن می‌کند |
| `--preset <cloudflare\|google\|generic>` | `cloudflare` | پریست probe. بدون هدف دیگر، `cloudflare` و `google` رنج‌های داخلی IPv4 خودشان را اسکن می‌کنند؛ `generic` هدف لازم دارد |
| `--sni <DOMAIN>` | از پریست/کانفیگ | مقدار SNI در TLS و `Host` پیش‌فرض |
| `--host <HOST>` | همان SNI | هدر `Host` در درخواست HTTP |
| `--path <PATH>` | از پریست/کانفیگ | مسیر درخواست HTTP (باید با `/` شروع شود) |
| `--expect <TEXT>` | از پریست | متنی که باید در بدنه‌ی پاسخ باشد (روی پریست اولویت دارد) |
| `--no-expect` | خاموش | غیرفعال کردن شرط متن؛ هر پاسخ `2xx`/`3xx` پذیرفته می‌شود |
| `--mode <tcp\|tls\|http>` | `http` یا کانفیگ | عمق تست |
| `--websocket` | خودکار برای کانفیگ WS | ارسال هدرهای `Upgrade: websocket` و پذیرش HTTP `101` |
| `--ports <LIST>` | `443` / inline / کانفیگ | پورت‌ها با کاما: `443,2053,8443`. اگر ندهی، پورت‌های `ip:port` یا پورت کانفیگ استفاده می‌شوند |
| `--concurrency <N>` | `64` | تعداد probe هم‌زمان |
| `--timeout-ms <MS>` | `3000` | مهلت هر مرحله (TCP / TLS / HTTP) |
| `--limit <N>` | — | حداکثر تعداد IP برای اسکن (در حالت تصادفی بدون limit، پیش‌فرض ۱۰۰۰) |
| `--random` | خاموش | انتخاب آی‌پی‌های تصادفی و **متمایز** از رنج‌ها به‌جای اسکن ترتیبی |
| `-o, --output <FILE>` | — | ذخیره‌ی نتایج موفق (`.json` = جزئیات کامل، بقیه = هر خط `ip:port`) |
| `-v, --verbose` | خاموش | چاپ آی‌پی‌های ناموفق همراه با علت خطا |
| `--no-progress` | خاموش | حذف نوار پیشرفت (مناسب لاگ گرفتن یا اجرای خودکار) |

> **نکته‌ی PowerShell 5:** آرگومان خالی مثل `--expect ""` ممکن است حذف شود؛ به‌جای آن از `--no-expect` استفاده کن.

## منبع آی‌پی کشوری

انتخاب کشور هیچ ارتباط شبکه‌ای ایجاد نمی‌کند و هیچ لیستی دانلود نمی‌شود:

- **در اپ (دسکتاپ + اندروید):** در **TARGETS** منبع **Country** را بزن، با نام یا کد ISO جست‌وجو کن و کشور را از لیست انتخاب کن. اسکن کشوری به‌طور پیش‌فرض IPv4 است؛ برای اضافه شدن IPv6 تیک **Include IPv6 ranges** را بزن.
- **در CLI:** از `--country IR`، `--country ir,de` یا نام کامل مثل `--country "South Korea"` استفاده کن (قابل تکرار یا جدا با کاما). برای اضافه شدن پیشوندهای IPv6 همان کشور `--include-ipv6` را هم بده؛ `--list-countries` همه‌ی کشورهای پشتیبانی‌شده و تعداد پیشوندهایشان را نشان می‌دهد.
- **ترکیب منابع:** در CLI رنج‌های کشوری با مقادیر `--cidr` و ورودی‌های `--file` ادغام می‌شوند. در اپ انتخابگر منبع یک حالت را انتخاب می‌کند: **Cloudflare**، **Country** یا **Custom list**.
- **چرا پیش‌فرض IPv4 است:** بلوک‌های واگذاری IPv6 نسبت به IPv4 به‌طور نجومی بزرگ‌ترند؛ اگر نمونه‌گیری تصادفی روی هر دو خانواده انجام شود تقریباً همه‌ی آی‌پی‌های انتخابی IPv6 می‌شوند. پیش‌فرض IPv4 باعث می‌شود اسکن کشوری قابل‌پیش‌بینی و روی شبکه‌های فیلترشده کاربردی بماند.

**داده‌ها:** پیشوندهای همراه از [ipverse/country-ip-blocks](https://github.com/ipverse/country-ip-blocks) (مجوز CC0-1.0) گرفته شده‌اند که از فایل‌های واگذاری پنج RIR منطقه‌ای تجمیع می‌شود: ۲۳۸ کشور / منطقه، ۱۸۰٬۵۶۶ پیشوند IPv4 + ۷۰٬۱۳۹ پیشوند IPv6 (حدود ۳٫۸ مگابایت)، اسنپ‌شات **2026-12-24**، که از `data/countries/` از طریق `src/country_data.rs` در همه‌ی باینری‌ها کامپایل می‌شود. این لیست‌ها نشان می‌دهند بلوک‌ها رسماً به کجا **واگذار/ثبت** شده‌اند، نه موقعیت جغرافیایی دقیق کاربران — شبکه‌های CDN و anycast ممکن است در یک کشور ثبت شده باشند ولی از چند کشور سرویس بدهند (مثلاً رنج‌های کلادفلر در آمریکا ثبت شده‌اند). برای به‌روزرسانی داده‌های همراه:

```bash
python scripts/update-country-ranges.py
```

این اسکریپت آخرین نسخه‌ی upstream را دانلود می‌کند، `data/countries/` و `src/country_data.rs` را بازنویسی می‌کند و تاریخ اسنپ‌شات و فایل مجوز CC0 را ثبت می‌کند.

## پریست و رنج‌های Google

- **در اپ:** در بخش **TARGETS** یا **PROBE** گزینه‌ی **Google** را بزن — هر دو خودکار با هم هماهنگ می‌شوند تا تست گوگل روی رنج‌های فرانت‌اند گوگل انجام شود نه رنج‌های کلادفلر. همین رنج‌ها با دکمه‌ی **Fill Google ranges** در Custom list هم در دسترس‌اند.
- **در CLI:** دستور `ip-scanner --preset google --random --limit 500 --output clean-google.txt` اگر `--cidr` / `--file` / `--country` ندهی از رنج‌های داخلی Google استفاده می‌کند. هدف‌های صریح همچنان بر رنج‌های داخلی اولویت دارند.
- فرانت‌اندهای anycast گوگل بیشتر از کلادفلر تغییر می‌کنند. لیست همراه یک اسنپ‌شات منتخب است (۲۶ CIDR، ۷٬۱۶۸ آدرس IPv4 که در 2027-01-01 با `www.google.com/generate_204` تست شده‌اند). اگر منطقه‌ی تو به پیشوندهای دیگری می‌چرخد، آن‌ها را در Custom list یا `ranges/google-v4.txt` اضافه کن یا فایل رنج خودت را بده.

## ورود کانفیگ پروکسی (اختیاری)

کانفیگ واقعی‌ات را به اسکنر بده تا تنظیمات probe را استخراج کند و بهترین IPها را برای همان کانفیگ پیدا کند:

| ورودی | مثال |
|---|---|
| لینک اشتراک | `vless://…`، `vmess://…` (JSON به‌صورت base64)، `trojan://…` |
| JSON نوع Xray / V2Ray | `outbounds` شامل خروجی `vless` / `vmess` / `trojan` و `streamSettings` |
| JSON نوع sing-box | خروجی با `type`، `server`، `server_port`، `tls`، `transport` |
| YAML نوع Clash / Clash.Meta | لیست `proxies:` شامل `ws-opts`، `tls`، `servername`، `reality-opts` یا یک اسنیپت پروکسی |

- **CLI:** `ip-scanner --config my-config.txt --random --limit 1000 --output clean-ips.txt` (یا خود لینک / JSON / YAML را مستقیم به `--config` بده). کانفیگ SNI، Host، مسیر، پورت و حالت را تعیین می‌کند؛ فلگ‌های صریح مثل `--sni` / `--mode` / `--ports` همچنان اولویت دارند. بدون هدف دیگر، رنج‌های داخلی Cloudflare اسکن می‌شوند که حالت معمول کانفیگ‌های پشت CDN است. برای هدف دیگر از `--preset google` یا `--file` / `--cidr` استفاده کن.
- **در اپ:** کانفیگ را در کارت **CONFIG (اختیاری)** paste کن یا با **Load file…** بارگذاری کن و **Parse & apply** را بزن. پریست به **Custom** تغییر می‌کند، SNI / Host / path / پورت / حالت پر می‌شوند و در صورت نیاز WebSocket upgrade روشن می‌شود. منبع آی‌پی را در **TARGETS** بررسی یا تغییر بده (برای کانفیگ‌های پشت CDN معمولاً Cloudflare).
- **مدیریت ترنسپورت:** کانفیگ‌های WebSocket (`ws` / `httpupgrade`) هندشیک HTTP Upgrade می‌فرستند و HTTP `101` را می‌پذیرند؛ کانفیگ‌های TLS/TCP از حالت TLS استفاده می‌کنند؛ کانفیگ‌های Reality فقط TCP + هندشیک TLS/اعتبار گواهی را بررسی می‌کنند؛ کانفیگ‌های بدون TLS به بررسی TCP برمی‌گردند. برای gRPC / HTTP2 / xhttp فقط TLS بررسی می‌شود چون ترنسپورت کامل پیاده‌سازی نشده. اسکنر هرگز به سرور داخل کانفیگ وصل نمی‌شود — فقط IPهای کاندید را با پارامترهای استخراج‌شده تست می‌کند.

## سناریوی اینترنت ملی و «آی‌پی سفید»

در اینترنت ملی یا موج‌های فیلترینگ شدید، بخش زیادی از اینترنت جهانی قطع است و فقط برخی آی‌پی‌ها، پورت‌ها یا SNIها عبور می‌کنند. این ابزار دقیقاً برای همین شرایط ساخته شده:

1. **روی همان شبکه‌ای که می‌خواهی استفاده کنی اجرا کن** — همان دستگاه (یا حداقل همان گوشی/کامپیوتر و همان اپراتور). به همین دلیل نسخه‌ی اندروید ساخته شده: از روی همان گوشی‌ای اسکن کن که می‌خواهد از آی‌پی تمیز استفاده کند.
2. رنج‌ها یا لیست آی‌پی‌های کاندید را بده (مثلاً رنج‌های CDN).
3. حالت تست را با هدف خودت هماهنگ کن:
   - فقط می‌خواهی بدانی کدام آی‌پی‌ها «زنده» هستند؟ → `--mode tcp`
   - می‌خواهی TLS با SNI خاصی (مثلاً دامنه‌ای در لیست سفید) عبور کند؟ → `--mode tls --sni <domain>`
   - می‌خواهی سرویس واقعی به یک درخواست کامل HTTPS جواب بدهد؟ → `--mode http` با `--sni` / `--host` / `--path` / `--expect` مناسب
4. خروجی را در فایل بریز و آی‌پی‌های موفق را در کلاینت یا کانفیگ خودت استفاده کن.

چون ابزار به DNS وابسته نیست، مسمومیت یا خرابی DNS مانع پیدا کردن آی‌پی‌های سالم نمی‌شود. توجه کن که «تمیز بودن» نسبی است: یک آی‌پی ممکن است برای یک SNI، پورت یا سرویس عبور کند و برای دیگری نه — دقیقاً به همین دلیل `--sni`، `--ports` و `--mode` قابل تنظیم‌اند.

## ساخت از سورس

### پیش‌نیازها

- Rust stable (روی ویندوز ابزار MSVC، روی لینوکس/مک ابزار پیش‌فرض)
- ویندوز: MSVC Build Tools (بار کاری C++) برای لینک کردن؛ بدون Node.js و بدون WebView2
- رابط گرافیکی لینوکس: `pkg-config`، OpenGL (`libgl1-mesa-dev`، `libegl1-mesa-dev`)، X11/XCB، `libxkbcommon-dev`، `libwayland-dev`، `libxcursor-dev`، `libxrandr-dev`، `libxi-dev`
- مک: Xcode Command Line Tools
- اندروید: Android SDK (platform 35، build-tools 35.0.0)، Android NDK 27، JDK 17، تارگت‌های Rust یعنی `aarch64-linux-android` و `armv7-linux-androideabi`، و `cargo-apk`

### تست و بیلد

```bash
cd ip-scanner
cargo test --release

# CLI (هر سیستم‌عامل دسکتاپ)
cargo build --release

# GUI دسکتاپ (در لینوکس نیاز به پکیج‌های dev بالا دارد)
cargo build --release --manifest-path gui/Cargo.toml --bin ip-scanner

# نصب‌کننده‌ی ویندوز (بعد از کپی GUI به dist/IP Scanner.exe)
cargo build --release --manifest-path gui/Cargo.toml --bin ip-scanner-setup
```

خروجی‌ها: `target/release/ip-scanner` (CLI)، `gui/target/release/ip-scanner` (GUI) و سپس نصب‌کننده در `gui/target/release/ip-scanner-setup.exe`.

در ویندوز اسکریپت یک‌مرحله‌ای همه‌چیز را می‌سازد و در `dist\` می‌گذارد:

```powershell
powershell -ExecutionPolicy Bypass -File build.ps1
```

همین اسکریپت `dist\` را با CLI، GUI و نصب‌کننده‌ی نسخه‌دار به‌روز می‌کند. روی مک و لینوکس از `build.ps1` استفاده نمی‌شود — CLI و GUI را با Cargo طبق بالا بساز و در مک در صورت نیاز فایل GUI را داخل یک بسته‌ی `.app` بگذار.

### ساخت APK اندروید

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install --git https://github.com/rust-mobile/cargo-apk.git --rev c34e8364b40c5929fef9bfe29b927f741f648734 cargo-apk

# این متغیرها را به SDK / NDK / JDK خودت اشاره بده
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.2.12479018"
export JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64

cd gui
cargo apk build --release --lib                         # یونیورسال (هر دو ABI)
cargo apk build --release --lib --target aarch64-linux-android   # فقط arm64-v8a
cargo apk build --release --lib --target armv7-linux-androideabi # فقط armeabi-v7a
```

APKهای امضاشده در `gui/target/release/apk/ip-scanner.apk` ساخته می‌شوند. برای امضای انتشار، `CARGO_APK_RELEASE_KEYSTORE` و `CARGO_APK_RELEASE_KEYSTORE_PASSWORD` را تنظیم کن (یا بگذار CI یک کلید بسازد).

> اگر Cargo از پشت پروکسی نمی‌تواند به crates.io وصل شود، قبل از بیلد `HTTP_PROXY` / `HTTPS_PROXY` (و در صورت خطای HTTP/2 مقدار `CARGO_HTTP_MULTIPLEXING=false`) را تنظیم کن.

## انتشار خودکار

| ورک‌فلو | وظیفه |
|---|---|
| [`ci.yml`](.github/workflows/ci.yml) | تست موتور/CLI و بررسی GUI و نصب‌کننده روی لینوکس، ویندوز و مک در هر push و pull request |
| [`build-cli.yml`](.github/workflows/build-cli.yml) | ورک‌فلوی قابل فراخوانی: ساخت CLI برای لینوکس x64 / arm64 / armv7، مک Intel / Apple Silicon و ویندوز x64 |
| [`build-gui.yml`](.github/workflows/build-gui.yml) | ورک‌فلوی قابل فراخوانی: ساخت GUI دسکتاپ برای لینوکس، مک (بسته‌ی `.app` برای Intel و Apple Silicon) و ویندوز، به‌همراه نصب‌کننده و بسته‌های پرتابل ویندوز |
| [`build-android.yml`](.github/workflows/build-android.yml) | ورک‌فلوی قابل فراخوانی: ساخت و امضای APK یونیورسال، `arm64-v8a` و `armeabi-v7a` با Android SDK/NDK |
| [`release.yml`](.github/workflows/release.yml) | با تگ‌های `v*` (یا اجرای دستی) فعال می‌شود: سه ورک‌فلوی بیلد را صدا می‌زند، همه‌ی خروجی‌ها را جمع می‌کند، `SHA256SUMS.txt` را می‌سازد و GitHub Release را منتشر می‌کند |

push کردن تگی مثل `v1.3.0` ورک‌فلوی انتشار را شروع می‌کند. هر کدام از ورک‌فلوهای بیلد را می‌توان از تب Actions به‌صورت دستی هم اجرا کرد.

سکرت‌های اختیاری امضای اندروید (در **Settings → Secrets and variables → Actions** مخزن):

| سکرت | کاربرد |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | فایل keystore انتشار (`.jks`) به‌صورت Base64 با یک کلید |
| `ANDROID_KEYSTORE_PASSWORD` | رمز keystore (توسط `cargo-apk` به‌عنوان رمز کلید هم استفاده می‌شود) |

## ساختار مخزن

```text
src/                       اسکنر CLI و کتابخانه‌ی مشترک probe
  main.rs                  نقطه‌ی ورود CLI، پیشرفت، خلاصه و خروجی
  lib.rs                   خروجی‌های کتابخانه برای CLI و GUI
  input.rs                 پارس IP / CIDR / ip:port و انتخاب IP
  countries.rs             جست‌وجوی کشور، رنج‌های آفلاین و جدول --list-countries
  country_data.rs          جدول تولیدشده از data/countries/*.txt (دستی ویرایش نشود)
  targets.rs               رنج‌های داخلی IPv4 کلادفلر و گوگل
  config.rs                پارسر کانفیگ پروکسی (لینک VLESS / VMess / Trojan، JSON، YAML)
  probe.rs                 موتور تست TCP / TLS / HTTP (+ WebSocket)
data/countries/            رنج‌های آفلاین IPv4 + IPv6 کشورها (ipverse، مجوز CC0-1.0)
scripts/update-country-ranges.py  به‌روزرسانی data/countries/ و src/country_data.rs
ranges/                    رنج‌های رسمی IPv4/IPv6 کلادفلر و رنج‌های منتخب IPv4 گوگل
gui/                       کتابخانه‌ی مشترک GUI + اپ دسکتاپ + نصب‌کننده + متادیتای اندروید
  src/app.rs               رابط مشترک egui (دسکتاپ و اندروید، چیدمان جمع‌وجور واکنش‌گرا)
  src/lib.rs               کتابخانه / نقطه‌ی ورود اندروید (android_main)
  src/main.rs              نقطه‌ی ورود دسکتاپ
  src/android.rs           لایه‌ی اندروید: اشاره‌گر activity، پوشه‌ی ذخیره‌سازی و کلیپ‌بورد JNI
  src/bin/setup.rs         نصب‌کننده / حذف‌کننده‌ی ویندوز
  android-res/             آیکون‌های لانچر اندروید (mipmap-*)
  assets/icon.ico          آیکون برنامه و منابع نسخه‌ی ویندوز
logo/                      بنر و لوگوی استفاده‌شده در مستندات
dist/                      فایل‌های اجرایی آماده‌ی ویندوز
build.ps1                  بیلد یک‌مرحله‌ای CLI + GUI + نصب‌کننده‌ی ویندوز
.github/workflows/         CI، بیلدهای قابل‌استفاده‌ی مجدد و انتشار خودکار
```

## امنیت و استفاده‌ی مسئولانه

IP Scanner فقط تست‌های استاندارد اتصال TCP، TLS و HTTPS روی آدرس‌هایی که خودت می‌دهی انجام می‌دهد. هیچ اکسپلویت، حمله یا تغییری در سرورها انجام نمی‌دهد. فقط رنج‌ها و سرورهایی را اسکن کن که اجازه‌ی تستشان را داری و قوانین شبکه و منطقه‌ی خودت را رعایت کن. روی خطوط ضعیف concurrency را پایین بیاور تا خودت هم قطعی ایجاد نکنی.

## عیب‌یابی

- **هیچ آی‌پی موفقی پیدا نشد:** timeout را بیشتر کن، پریست / SNI / مسیر دیگری را امتحان کن، هدف‌های بیشتری بده یا concurrency را کمتر کن. زیر فیلترینگ شدید اول با حالت `tls` یا `tcp` بررسی کن که مسیر اصلاً باز است یا نه.
- **آی‌پی‌های کلادفلر برای کلادفلر کار می‌کنند ولی برای سرویس من نه:** دامنه‌ی تو باید پشت کلادفلر باشد و SNI باید همان دامنه باشد — از `--preset generic --sni your-domain.example` (یا پریست Custom domain در GUI) استفاده کن، یا کانفیگت را با `--config` وارد کن.
- **پریست Google چیزی پیدا نکرد:** مطمئن شو رنج‌های Google را اسکن می‌کنی نه کلادفلر. در اپ انتخاب **Google** این کار را خودکار انجام می‌دهد؛ در CLI `--preset google` را بدون `--cidr` / `--file` بزن تا رنج‌های داخلی استفاده شوند، یا `ranges/google-v4.txt` را بده. فرانت‌اندهای گوگل تغییر می‌کنند؛ در صورت نیاز رنج‌های جدید را در Custom list اضافه کن.
- **لیست دلخواه برای همه‌ی IPها شکست می‌خورد:** پریست probe باید با لیست بخواند. IPهای کلادفلر پریست Cloudflare می‌خواهند، IPهای گوگل پریست Google، و دامنه/IP دلخواه پریست **Custom** با SNI / Host / path درست. اپ وقتی پریست نخواند هشدار می‌دهد و خطای پارس را زنده نشان می‌دهد. خطوط ذخیره‌شده‌ی `ip:port` پذیرفته می‌شوند و وقتی **Ports** / `--ports` روی `443` پیش‌فرض باشد پورت inline استفاده می‌شود.
- **ورود کانفیگ می‌گوید SNI لازم است:** سرور کانفیگ یک آدرس IP است (یا دامنه ندارد) و SNI قابل استخراج نیست. دامنه را در CLI با `--sni` بده یا در اپ در فیلد **SNI** تایپ کن.
- **نتیجه با گذشت زمان عوض می‌شود:** طبیعی است. آی‌پی تمیز به اپراتور، منطقه و شرایط فعلی فیلترینگ بستگی دارد؛ هر چند وقت یک‌بار دوباره اسکن کن.
- **اسکن کند است یا اتصال قطع می‌شود:** concurrency را کمتر کن (مثلاً ۱۶ تا ۳۲) و timeout را بیشتر. از اسکن ترتیبی رنج‌های عظیم روی خط ضعیف پرهیز کن.
- **رنج‌های بزرگ رد می‌شوند:** رنج‌های بزرگ‌تر از سقف حافظه (بیش از ۱٬۰۰۰٬۰۰۰ آی‌پی) نیاز به `--random --limit N` دارند؛ رنج‌های IPv6 (کلادفلر یا کشورها با IPv6 فعال) بسیار بزرگ‌اند و همیشه باید این‌طور نمونه‌گیری شوند.
- **PowerShell آرگومان `--expect ""` را حذف می‌کند:** از `--no-expect` استفاده کن.
- **رنج‌های کشوری با جایی که IP به نظر می‌رسد نمی‌خواند:** لیست‌های همراه داده‌ی واگذاری/ثبت RIR هستند، نه موقعیت جغرافیایی دقیق. رنج‌های anycast و CDN ممکن است در یک کشور ثبت شده باشند ولی از کشور دیگری پاسخ بدهند؛ با `--list-countries` یا انتخابگر اپ نام و کد دقیق کشورها را ببین.
- **جست‌وجوی کشور در اپ چیزی نشان نمی‌دهد:** عبارت جست‌وجو را پاک کن یا کد ISO را امتحان کن (`IR`، `DE`، `US`). چند نام مستعار مثل `USA`، `UK`، `UAE` و `Turkey` در CLI پذیرفته می‌شوند.
- **GUI لینوکس اجرا نمی‌شود:** کتابخانه‌های runtime (`libgl1`، `libegl1`، `libxkbcommon0`، `libx11-6`، `libwayland-client0`) را نصب کن و مطمئن شو `chmod +x ip-scanner` را زده‌ای. اپ به سشن X11 یا Wayland با OpenGL نیاز دارد (رندر نرم‌افزاری Mesa هم کار می‌کند).
- **دیالوگ ذخیره در لینوکس باز نمی‌شود:** `xdg-desktop-portal` و یک backend مثل `xdg-desktop-portal-gtk` را نصب کن؛ یا از `--output` در CLI استفاده کن.
- **مک می‌گوید اپ خراب است یا باز نمی‌شود:** صفت quarantine را با `xattr -dr com.apple.quarantine "IP Scanner.app"` حذف کن، یا راست‌کلیک → **Open** بزن.
- **اندروید APK را نصب نمی‌کند:** برای اپی که APK را باز می‌کند **Install unknown apps** را فعال کن؛ اگر نسخه‌ی قبلی با امضای CI نصب بوده اول حذفش کن. اگر مطمئن نیستی گوشی‌ات چه ABIای دارد، APK یونیورسال را نصب کن.
- **خروجی‌های اندروید پیدا نمی‌شوند:** `Save TXT` / `Save JSON` در `Android/data/com.parsatech0.ipscanner/files/` می‌نویسند؛ از اپ Files سیستم، یک فایل‌منیجر با دسترسی به Android/data، یا `adb pull /sdcard/Android/data/com.parsatech0.ipscanner/files/` استفاده کن.
- **SmartScreen جلوی نصب‌کننده را می‌گیرد:** روی **More info → Run anyway** بزن؛ فایل‌ها امضا نشده‌اند.
- **آنتی‌ویروس به نصب‌کننده گیر می‌دهد:** نصب‌کننده‌ی خوداستخراجی نوشته‌شده با Rust است که اپ را داخل خود دارد و میانبر می‌سازد؛ برای نصب‌کننده‌های امضانشده این یک هشدار مثبت کاذب رایج است.

## مشارکت

ایشو و پول‌ریکوئست پذیرفته می‌شود. لطفاً نسخه‌ی برنامه، سیستم‌عامل (و در اندروید نسخه‌ی اندروید / ABI)، رابط (GUI دسکتاپ / اندروید / CLI / نصب‌کننده)، گزینه‌های دقیق استفاده‌شده و خروجی مرتبط را بنویس — بدون نام میزبان‌های حساس.

## مجوز

IP Scanner تحت [مجوز MIT](LICENSE) منتشر شده است.
