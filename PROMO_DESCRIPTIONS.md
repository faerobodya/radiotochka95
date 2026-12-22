# 📣 Готові описи, теги та тексти для просування «Радіо-Точка 95»

Копіюй і вставляй потрібний текст на GitHub, у TikTok, YouTube Shorts, Reddit, Telegram чи Google/Microsoft сервіси.

---

## 1. GitHub — Налаштування репозиторію («About»)

**Short Description (Опис у шапці справа, до 160 символів):**
> 📻 Ретро радіо-плеєр у стилі 90-х для Windows (Rust), Android 2.3–10+ та Google TV: Суспільне, гірлянди, Video-GIF, еквалайзер, запис пісень і ріалтони Nokia.

**Website:**
> `https://radiotochka95.netlify.app/`

**Topics (теги GitHub — додай усі через пробіл):**
`rust` `windows` `retro` `win95` `winamp` `radio-player` `ukraine` `suspilne` `android` `google-tv` `android-tv` `chromecast` `egui` `pixel-art` `90s`

---

## 2. GitHub Releases — Опис релізу `v1.3.1`

```markdown
## 📻 Радіо-Точка 95 — v1.3.1 (Windows + Android + Google TV)

🌐 **Сайт і всі завантаження:** https://radiotochka95.netlify.app/

### Що нового в v1.3.1:
- **Без фризів під час ефіру:** неблокуючий аудіо-буфер `try_lock()` зі стартовим джиттер-буфером ~185 мс і оптимізоване перемальовування UI без зайвого копіювання обкладинок щокадру.
- **Цифровий підпис SHA-256 + Windows PE-ресурси:** додано іконку, маніфест `asInvoker` та метадані `VERSIONINFO` для зменшення хибних спрацювань Defender.
- **Реальні Video-GIF + Панель крутості:** 6 піксель-арт сцен + підтримка власних `.gif`, повний екран (`F11`), окреме вікно історії та 5-смуговий еквалайзер із пресетами.
- **Google TV / Android TV (Xiaomi Mi Box тощо):** окремий APK під пульт ДУ (`Radiotochka95-GoogleTV.apk`) із VFD-осцилографом, гірляндою та снігом.
- **Робоча «📻 Програма передач»:** оновлений парсер `ukr.radio` з індикатором `🔴 ЗАРАЗ В ЕФІРІ`.
```

---

## 3. TikTok / YouTube Shorts / Instagram Reels (для вірусного трафіку)

### Варіант A — Ностальгія + Кнопковий телефон (найвищий CTR!)
**Заголовок на відео:**
> Зробив українську радіоточку з 90-х на ПК і нарізаю ріалтони на стару Nokia 📻📱

**Опис під відео:**
> Пам'ятаєш, як на кухні висіла радіоточка? Зробив ретро-плеєр «Радіо-Точка 95» на Rust: Українське Радіо, Промінь, Культура, Хіт ФМ, неонові гірлянди, реальні Video-GIF і нарізка ріалтонів для кнопкового телефону! Є версія навіть для старого Android 2.3 і Google TV / Mi Box.
> 
> 🔗 Завантажити безкоштовно (без реклами): radiotochka95.netlify.app
> 
> #радіо #ностальгія #90ті #україна #winamp #ретро #нокіа #суспільне #програмування #rust

### Варіант B — Google TV / Старий Android
**Заголовок на відео:**
> Оживив старий Android і Mi Box ретро-радіо з гірляндами 📺🎄

**Опис під відео:**
> Поставив «Радіо-Точка 95» на приставку Google TV / Xiaomi Mi Box — працює з пульта, є живий еквалайзер, сніг, гірлянда і відлік до Нового року!
> 
> Посилання в шапці профілю або шукай у Google: radiotochka95.netlify.app
> 
> #googletv #androidtv #mibox #ретро #радіо #новийрік #українськерадіо

---

## 4. Пост для Reddit (`r/ukraine_dev`, `r/ukraina`, `r/vintagecomputing`) або Telegram / DOU

**Заголовок:**
> Зробив фанатський ретро радіо-плеєр «Радіо-Точка 95» у стилі 90-х (Rust + APK для старого Android 2.3 і Google TV)

**Текст:**
> Привіт спільното! Хотілося повернути теплий вайб старої кухонної радіоточки, Winamp 90-х та GeoCities, але з сучасними фічами:
>
> - **ПК-додаток на Rust (Windows x64 + інсталятор):** 3 скіни (Радіо-Точка 1995, Новорічна Гірлянда 1998, GeoCities 97), 6 анімованих Video-GIF сцен, 5-смуговий живий еквалайзер, режим звучання «Радіо-точка DSP», Chromecast на ТБ, повноекранний режим (`F11`).
> - **Запис цілих пісень + «Кнопковий телефон»:** можна поставити запис наступної пісні з автостопом і нарізати MP3/WAV ріалтон прямо на стару мобілу.
> - **Окремі легкі APK (~41 КБ):** для ретро-смартфонів Android 2.3–10+ та для телевізорів/приставок Google TV (з D-Pad пультом і ТБ-банером).
> - **Станції:** Суспільне Радіо (Радіоточка, УР-1, Промінь, Культура, Тиса-ФМ, RUI), Хіт FM, Radio ROKS, FaeroFM.
>
> Проєкт 100% безкоштовний, фанатський, без реклами. Буду радий відгукам і фідбеку!
> 🌐 Сайт і завантаження: https://radiotochka95.netlify.app/

---

## 5. Подача в Microsoft SmartScreen (щоб прибрати попередження Defender для всіх)

Перейдіть на https://www.microsoft.com/en-us/wdsi/filesubmission → оберіть **Software developer** → завантажте `Radiotochka95-Setup.exe` / вкажіть URL та вставте опис:

> This is an open/fan-made, non-commercial internet radio player ("Radiotochka 95" v1.3.1) written in Rust (`eframe`/`egui` + `cpal` + `symphonia`) and packaged with Inno Setup 6. It plays public Ukrainian radio streams, applies a software 5-band audio equalizer, records live streams to local MP3 files, and casts to local Chromecast devices. Both `radiotochka-95.exe` and `Radiotochka95-Setup.exe` contain full Win32 VERSIONINFO resources and SHA-256 Authenticode signatures. Official website: https://radiotochka95.netlify.app/

---

## 6. Код ретро-кнопки `88×31` для обміну з дружніми сайтами

```html
<a href="https://radiotochka95.netlify.app/" target="_blank"><img src="https://radiotochka95.netlify.app/button.gif" alt="Радіо-Точка 95" width="88" height="31" border="0"></a>
```
