<div align="center">
  <img src="https://radiotochka95.netlify.app/assets/logo.png" alt="Радіо-Точка 95 — Суспільне Радіо у стилі 90-х" width="520" />
  <h1>📻 Радіо-Точка 95 (v1.3.1)</h1>
  <p><strong>Автентичний ретро радіо-плеєр епохи 90-х: кухонна радіоточка, Winamp, неонові гірлянди, реальні Video-GIF, нарізка ріалтонів на кнопковий телефон, Chromecast та окремі додатки для Windows, Android (від 2.3!) і Google TV.</strong></p>
  <p>
    <a href="https://radiotochka95.netlify.app/">🌐 Офіційний сайт</a> •
    <a href="https://radiotochka95.netlify.app/downloads/Radiotochka95-Setup.exe">💾 Завантажити Windows Setup</a> •
    <a href="https://radiotochka95.netlify.app/downloads/Radiotochka95-Android-2.3-5.0.apk">🤖 Android 2.3–10+ APK</a> •
    <a href="https://radiotochka95.netlify.app/downloads/Radiotochka95-GoogleTV.apk">📺 Google TV / Mi Box APK</a>
  </p>
  <img src="https://radiotochka95.netlify.app/button.gif" alt="Радіо-Точка 95 88x31" width="88" height="31" />
</div>

---

> [!NOTE]
> **Малесенька примітка:** Цей проєкт не має жодного відношення до АТ «НСТУ» (Суспільне Мовлення), Українського Радіо, Хіт ФМ, Radio ROKS, FaeroFM чи інших згаданих мовників. Це **чисто фанатська некомерційна розробка, створена за допомогою штучного інтелекту (ШІ)** у ретро-естетиці 90-х років. Ми не підтримуємо війну та не додаємо федеральні канали.

---

## ✨ Основні можливості (v1.3.1)

### 🖥 ПК-версія для Windows x64 (Rust + egui + Symphonia)
- **3 справжні ретро-скіни 90-х:**
  - `📻 Радіо-Точка 1995` — теплий бакелітовий корпус, перфорована решітка динаміка, лампочка «МЕРЕЖА», аналогова крутилка гучності та стрілкові VU-метри.
  - `🎄 Новорічна Гірлянда 1998` — нічний режим із мерехтливими неоновими лампочками гірлянди, снігопадом та живим **VFD-відліком до Нового року**.
  - `🌐 GeoCities / Win95 1997` — класичні форми Win95, райдужні лінійки й ретро-анімації 90-х.
- **«✨ Панель крутості» + Реальні Video-GIF:**
  - 6 вбудованих піксель-арт анімацій (*Кібер-ПК*, *Зимове Кафе*, *Нічна Кімната*, *Міст*, *Неоновий Дощ*, *Стрімер*) + папка для власних `.gif` відео-сцен із кнопкою миттєвого оновлення `🔄 GIF`.
  - Накладання 20-смугового VFD-спектра поверх відео, живий **CRT-осцилограф**, **Стіна GeoCities 90s** та затишний **Камін + Аналогові VU**.
- **Повноекранний режим (`F11`) та схована історія:**
  - Розгортання плеєра на весь екран (`⛶` / `F11`) без зайвого сміття — історія останніх пісень винесена в окреме спливаюче вікно **`📜 Історія`**.
- **5-смуговий еквалайзер і аудіо-процесор (DSP):**
  - Вкладки в налаштуваннях (*Еквалайзер і Звук*, *Вигляд і Свято*, *Запис і GIF*, *Оновлення*).
  - Реальна фільтрація в реальному часі: **5 смуг** (`60Hz`, `230Hz`, `910Hz`, `3.6kHz`, `12kHz`), **7 пресетів**, *Preamp*, *Стерео-ширина*, *Баланс L/R*, *Бас-буст (+Sub)*, *Лімітер* та фірмовий режим **«Звук Радіо-точки»**.
- **Цілі пісні в MP3 + вкладка «📱 Кнопковий телефон»:**
  - **«⏭ Записати наступну»** чекає початку треку та автоматично зупиняється в кінці, щоб пісня не обривалася.
  - Вбудована нарізка **ріалтонів MP3 або WAV 16kHz** під динамік старих телефонів Nokia / Siemens / Sony Ericsson + пряме перекидання на SD/USB або по Bluetooth (`fsquirt.exe`).
- **Робоча «📻 Програма передач» та обкладинки:**
  - Живе підвантаження сітки передач `ukr.radio` з маркером `🔴 ЗАРАЗ В ЕФІРІ`, плейлист TAVR Media, пошук обкладинок альбомів.
- **Chromecast на ТБ + автооновлення:**
  - Пошук пристроїв через mDNS / ручний IP (порт `8009`) + перевірка оновлень прямо з програми через `radiotochka95.netlify.app/version.json`.

### 🤖 Android-додаток (підтримка старих версій від Android 2.3.3 до Android 10+)
- Працює навіть на ретро-смартфонах на Android 2.3–5.0 (`41 КБ` нативний APK!).
- 3 ретро-теми, піксельний сніг, гірлянда, відлік до Нового року, усі 11 станцій, УКР/РУС інтерфейс, таймер сну (`15 / 30 / 60 хв`), запис наступної пісні та нарізка MP3-ріалтонів.
- **ТБ Cast (Chromecast)** доступний строго починаючи з **Android 10+**.

### 📺 Окремий додаток для Google TV / Android TV (Xiaomi Mi Box 2G тощо)
- Чистий 10-футовий інтерфейс під пульт ДУ (**D-Pad**, `CH+ / CH-`, `Play/Pause`), ТБ-банер для головного екрану Android TV (`LEANBACK_LAUNCHER`), 11 станцій, живий VFD-осцилограф, гірлянда, сніг, таймер сну та повноекранний режим **`⛶ ТВ-Екран`**.

---

## 📡 Список станцій
- **Суспільне Радіо:** Радіоточка (ДРТ-1), Українське Радіо (УР-1), Радіо Промінь (УР-2), Радіо Культура (УР-3), Тиса-ФМ, Radio Ukraine International (УР-4).
- **Музичні та незалежні:** Хіт FM, Radio ROKS, FaeroFM, а також (опціонально в RU-версії без жодних федеральних/провоєнних каналів) RFI Русский і Радіо Свобода.

---

## 🖼 Скріншоти

| Радіо-Точка 1995 | Новорічна Гірлянда 1998 |
| :---: | :---: |
| ![Радіо-Точка 1995](https://radiotochka95.netlify.app/screenshots/screen_radiotochka.png) | ![Новорічна 1998](https://radiotochka95.netlify.app/screenshots/screen_newyear.png) |

| GeoCities / Win95 1997 | Chromecast (ТБ) і Запис |
| :---: | :---: |
| ![GeoCities 1997](https://radiotochka95.netlify.app/screenshots/screen_geocities.png) | ![Chromecast](https://radiotochka95.netlify.app/screenshots/screen_chromecast.png) |

---

## 🛠 Збірка з вихідного коду

### Windows (Rust + Inno Setup 6)
Потрібні Rust (`x86_64-pc-windows-gnu`), `windres.exe` (MinGW-w64) для ресурсів `assets/app.rc` та опціонально Inno Setup 6:
```powershell
cargo test
cargo build --release
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" installer\radiotochka-95.iss
.\scripts\sign_windows.ps1
```

### Android / Google TV APK (Android SDK `build-tools 33.0.2`, без Gradle)
Компілюється напряму через `aapt.exe`, `javac`, `d8.jar`, `zipalign.exe` та `apksigner.jar` (під Android Mobile `minSdk=10` у `android/` та Google TV `minSdk=21` у `android-tv/`).

---

## 📄 Посилання, баги та підтримка
- 🌐 Сайт: [https://radiotochka95.netlify.app/](https://radiotochka95.netlify.app/)
- 🐞 Повідомити про баги: [bogdanmykhemail096@gmail.com](mailto:bogdanmykhemail096@gmail.com)
- 🏦 Добровільна безвідплатна підтримка проєкту (дарунок автору, 18+, не благодійний фонд і не плата за послуги, детальніше в [Правилах](website/terms.html)): [Монобанка](https://send.monobank.ua/jar/AEAPb4fVK6)
- 📜 Ліцензія: [MIT License](LICENSE)
