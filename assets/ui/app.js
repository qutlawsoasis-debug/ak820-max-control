/* AK820 Control v0.4.0 — Full frontend controller wired to native Rust HID backend via wry IPC */
(() => {
  "use strict";

  const BOARD_W = 15.5;
  const BOARD_H = 6.25;
  const CUSTOM_FX = 0x80;
  const MAX_ADV = 40;
  const MACRO_MAX = 100;
  const MACRO_REGION = 4008;

  // Exact 82-key matrix verified against real AK820 MAX HE (0C45:80B1) flash dump
  const KEYS = [
    [0,"Esc",0x29,0,0,1,0],[1,"F1",0x3A,1.25,0,1,0],[2,"F2",0x3B,2.25,0,1,0],[3,"F3",0x3C,3.25,0,1,0],[4,"F4",0x3D,4.25,0,1,0],
    [5,"F5",0x3E,5.5,0,1,0],[6,"F6",0x3F,6.5,0,1,0],[7,"F7",0x40,7.5,0,1,0],[8,"F8",0x41,8.5,0,1,0],
    [9,"F9",0x42,9.75,0,1,0],[10,"F10",0x43,10.75,0,1,0],[11,"F11",0x44,11.75,0,1,0],[12,"F12",0x45,12.75,0,1,0],[106,"Del",0x4C,14.5,0,1,1],
    [16,"`",0x35,0,1.25,1,1],[17,"1",0x1E,1,1.25,1,0],[18,"2",0x1F,2,1.25,1,0],[19,"3",0x20,3,1.25,1,0],[20,"4",0x21,4,1.25,1,0],
    [21,"5",0x22,5,1.25,1,0],[22,"6",0x23,6,1.25,1,0],[23,"7",0x24,7,1.25,1,0],[24,"8",0x25,8,1.25,1,0],[25,"9",0x26,9,1.25,1,0],
    [26,"0",0x27,10,1.25,1,0],[27,"-",0x2D,11,1.25,1,0],[28,"=",0x2E,12,1.25,1,0],[92,"Bksp",0x2A,13,1.25,1.5,1],[104,"Home",0x4A,14.5,1.25,1,1],
    [32,"Tab",0x2B,0,2.25,1.25,1],[33,"Q",0x14,1.25,2.25,1,0],[34,"W",0x1A,2.25,2.25,1,0],[35,"E",0x08,3.25,2.25,1,0],[36,"R",0x15,4.25,2.25,1,0],
    [37,"T",0x17,5.25,2.25,1,0],[38,"Y",0x1C,6.25,2.25,1,0],[39,"U",0x18,7.25,2.25,1,0],[40,"I",0x0C,8.25,2.25,1,0],[41,"O",0x12,9.25,2.25,1,0],
    [42,"P",0x13,10.25,2.25,1,0],[43,"[",0x2F,11.25,2.25,1,0],[44,"]",0x30,12.25,2.25,1,0],[60,"\\",0x31,13.25,2.25,1.25,1],[105,"PgUp",0x4B,14.5,2.25,1,1],
    [48,"Caps",0x39,0,3.25,1.75,1],[49,"A",0x04,1.75,3.25,1,0],[50,"S",0x16,2.75,3.25,1,0],[51,"D",0x07,3.75,3.25,1,0],[52,"F",0x09,4.75,3.25,1,0],
    [53,"G",0x0A,5.75,3.25,1,0],[54,"H",0x0B,6.75,3.25,1,0],[55,"J",0x0D,7.75,3.25,1,0],[56,"K",0x0E,8.75,3.25,1,0],[57,"L",0x0F,9.75,3.25,1,0],
    [58,";",0x33,10.75,3.25,1,0],[59,"'",0x34,11.75,3.25,1,0],[76,"Enter",0x28,12.75,3.25,1.75,1],[108,"PgDn",0x4E,14.5,3.25,1,1],
    [64,"Shift",0xE1,0,4.25,2,1],[65,"Z",0x1D,2,4.25,1,0],[66,"X",0x1B,3,4.25,1,0],[67,"C",0x06,4,4.25,1,0],[68,"V",0x19,5,4.25,1,0],
    [69,"B",0x05,6,4.25,1,0],[70,"N",0x11,7,4.25,1,0],[71,"M",0x10,8,4.25,1,0],[72,",",0x36,9,4.25,1,0],[73,".",0x37,10,4.25,1,0],
    [74,"/",0x38,11,4.25,1,0],[75,"Shift",0xE5,12,4.25,1.5,1],[90,"↑",0x52,13.5,4.25,1,1],[107,"End",0x4D,14.5,4.25,1,1],
    [80,"Ctrl",0xE0,0,5.25,1,1],[81,"Win",0xE3,1,5.25,1,1],[82,"Alt",0xE2,2,5.25,1,1],[83,"Space",0x2C,3,5.25,6.25,0],
    [84,"Alt",0xE6,9.25,5.25,1,1],[85,"Fn",0x00,10.25,5.25,1,1],[87,"Ctrl",0xE4,11.25,5.25,1.25,1],
    [88,"←",0x50,12.5,5.25,1,1],[89,"↓",0x51,13.5,5.25,1,1],[91,"→",0x4F,14.5,5.25,1,1],
  ].map(([id,label,hid,x,y,w,isMod]) => ({ id, label, hid, x, y, w, isMod: !!isMod }));

  const KEY_BY_ID = new Map(KEYS.map(k => [k.id, k]));
  const ALL_IDS = KEYS.map(k => k.id);
  const GROUPS = {
    all: ALL_IDS,
    wasd: [34, 49, 50, 51],
    arrows: [90, 88, 89, 91],
    frow: [1,2,3,4,5,6,7,8,9,10,11,12],
    nums: [17,18,19,20,21,22,23,24,25,26],
    alphas: [33,34,35,36,37,38,39,40,41,42,49,50,51,52,53,54,55,56,57,65,66,67,68,69,70,71],
    mods: [48,64,75,80,81,82,84,85,87],
    nav: [106,104,105,108,107],
  };

  const EFFECTS = [
    [0x00,"Off","Выкл",0,0,0],[0x01,"Static","Статика",1,0,0],[0x07,"Breathing","Дыхание",1,1,0],
    [0x08,"Spectrum","Спектр",0,1,0],[0x06,"Bloom","Цветение",0,1,0],[0x0B,"Wave","Волна",1,1,1],
    [0x10,"Flow","Поток",1,1,1],[0x0A,"Crosslines","Линии",1,1,1],[0x0C,"Peaks","Пики",1,1,1],
    [0x12,"Slanted rain","Дождь",1,1,1],[0x09,"Fountain","Фонтан",1,1,0],[0x11,"Ridges","Хребты",1,1,0],
    [0x13,"Pendulum","Маятник",1,1,0],[0x04,"Starry","Звёзды",1,1,0],[0x05,"Snowfall","Снег",1,1,0],
    [0x02,"React on","Реакт +",1,1,0],[0x03,"React off","Реакт −",1,1,0],[0x0D,"Burst","Вспышка",1,1,0],
    [0x0E,"Cross","Крест",1,1,0],[0x0F,"Ripple","Рябь",1,1,0],[0x80,"Per-key","Поклавишная",0,0,0],
  ].map(([id,en,ru,c,s,d]) => ({ id, en, ru, color: !!c, speed: !!s, dir: !!d }));

  const MOD_MASKS = [
    ["L-Ctrl",0x01],["L-Shift",0x02],["L-Alt",0x04],["L-Win",0x08],
    ["R-Ctrl",0x10],["R-Shift",0x20],["R-Alt",0x40],["R-Win",0x80],
  ];
  const SINGLE_HID = [
    ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("").map((c,i) => [c, 0x04+i]),
    ..."1234567890".split("").map((c,i) => [c, 0x1E+i]),
    ["-",0x2D],["=",0x2E],["[",0x2F],["]",0x30],["\\",0x31],[";",0x33],["'",0x34],["`",0x35],[",",0x36],[".",0x37],["/",0x38],
    ["Esc",0x29],["Tab",0x2B],["Caps",0x39],["Enter",0x28],["Bksp",0x2A],["Space",0x2C],
    ["Ins",0x49],["Del",0x4C],["Home",0x4A],["End",0x4D],["PgUp",0x4B],["PgDn",0x4E],
    ["Up",0x52],["Down",0x51],["Left",0x50],["Right",0x4F],["PrtSc",0x46],["ScrLk",0x47],["Pause",0x48],
    ...Array.from({length:12},(_,i)=>[`F${i+1}`,0x3A+i]),
    ["L-Ctrl",0xE0],["L-Shift",0xE1],["L-Alt",0xE2],["L-Win",0xE3],
    ["R-Ctrl",0xE4],["R-Shift",0xE5],["R-Alt",0xE6],["R-Win",0xE7],
  ];
  const MEDIA_KEYS = [
    ["Play/Pause",0xCD],["Stop",0xB7],["Prev",0xB6],["Next",0xB5],
    ["Vol +",0xE9],["Vol −",0xEA],["Mute",0xE2],["Media",0x183],
    ["Calc",0x192],["My PC",0x194],["Search",0x221],["Refresh",0x227],
  ];
  const MOUSE_KEYS = [["LMB",1],["RMB",2],["MMB",4],["Mouse 4",8],["Mouse 5",16]];
  const WHEEL_KEYS = [["Wheel ↑",1],["Wheel ↓",255]];

  const HID_NAMES = new Map(SINGLE_HID.map(([l,c]) => [c, l]));
  const MEDIA_NAMES = new Map(MEDIA_KEYS.map(([l,c]) => [c, l]));
  const MOUSE_NAMES = new Map(MOUSE_KEYS.map(([l,c]) => [c, l]));

  const I18N = {
    en: {
      tabs: { actuation:"Actuation", keymap:"Keymap", advanced:"Advanced", macros:"Macros", lighting:"Lighting", calibration:"Calibration", profiles:"Profiles", system:"System" },
      all:"All", arrows:"Arrows", alphas:"Alphas", mods:"Mods", nav:"Nav", clear:"Clear",
      save:"Save", saved:"Saved", apply:"Apply", reset:"Reset", remove:"Remove",
      actTitle:"Actuation & Rapid Trigger", actPoint:"Actuation point", rtOn:"Rapid Trigger", rtLink:"Link ↓ / ↑",
      rtPress:"Press reset (↓)", rtRel:"Release reset (↑)", cont:"Continuous RT", bopt:"Bottom damp",
      monTitle:"Live switch monitor", monSub:"Follows whichever key you press (0x66/0x67).", liveTest:"Live test", stop:"Stop",
      idle:"Idle", calibrated:"Calibrated", uncalibrated:"Uncalibrated",
      kmTitle:"Keymap", base:"Base", fn:"Fn", swap2:"Swap 2", resetKey:"Reset key", resetLayer:"Reset layer", combine:"Combine:",
      advTitle:"Advanced keys", advList:"Active bindings", addPair:"Add pair", addDks:"Add DKS", addMt:"Add Mod-Tap", addTgl:"Add Toggle",
      macTitle:"Macro studio", macList:"Macros", macName:"Name", rec:"Record", stopRec:"Stop rec", macAdd:"Add step", mouse:"Mouse", macNorm:"Uniform delay (ms)", macBind:"Bind to selected key", macSteps:"Timeline",
      ledFx:"Hardware effects", ledBr:"Brightness", ledSpd:"Speed", ledRb:"Multicolor", perKey:"Per-key color", perKeySub:"Turn Brush on and paint across keys above.",
      brushOn:"Brush on", brushOff:"Brush off", fill:"Fill:", grad:"Gradient:", themes:"Themes:",
      calTitle:"Sensor calibration", calStart:"Start calibration", calFinish:"Save & finish",
      profTitle:"Profiles", bkpTitle:"Backups", saveCur:"Save current", import:"Import", folder:"Folder", refresh:"Refresh", restore:"Restore",
      hwTitle:"Hardware settings", poll:"Polling rate", sleep:"Sleep timeout", dzTop:"Top dead zone", dzBot:"Bottom dead zone",
      stab:"Stability mode", adap:"Adaptive calibration", wake:"All-key wake", resetLbl:"Reset memory (0x0F)",
      appTitle:"Application", autoBkp:"Auto-backup before resets", tray:"Minimize to tray on close", autostart:"Start with Windows", autoUpd:"Auto-check GitHub updates",
      checkUpd:"Check updates", demoMode:"Demo mode", liveMode:"Connect USB", diagTitle:"Diagnostics & raw HID", copyRep:"Copy report", send:"Send",
      connecting:"Connecting to AK820 MAX HE", connHint:"Connect the keyboard with the USB cable (interface 0xFF68).",
      retry:"Retry USB", openDemo:"Open demo",
      ledQuirk:"Note: v1.06 firmware always reads back RGB as white on 0x13 — your chosen effect color is kept locally and still sent on Save.",
      calHint:"Reads all 82 magnetic sensors round-robin (0x64/0x65). Typing pauses while active — press every key fully down, then click Save & finish.",
      calClear:"Clear", lgOk:"Calibrated", lgUn:"Uncalibrated", lgDr:"Drift > 12 ADC",
      calSt:"Status", calRest:"Rest ADC", calBot:"Bottom ADC", calLive:"Live ADC", calTrv:"Travel", calDrift:"Rest drift",
      macNew:"+ New", macClear:"Clear", macTap:"+ Tap", macBindBtn:"Bind", kmFilter:"Filter keys…", profPh:"Profile name (e.g. CS2)",
    },
    ru: {
      tabs: { actuation:"Ход и RT", keymap:"Раскладка", advanced:"Функции", macros:"Макросы", lighting:"Подсветка", calibration:"Калибровка", profiles:"Профили", system:"Система" },
      all:"Все", arrows:"Стрелки", alphas:"Буквы", mods:"Модиф.", nav:"Навиг.", clear:"Снять",
      save:"Сохранить", saved:"Сохранено", apply:"Применить", reset:"Сброс", remove:"Удалить",
      actTitle:"Срабатывание и Rapid Trigger", actPoint:"Точка срабатывания", rtOn:"Rapid Trigger", rtLink:"Связать ↓ / ↑",
      rtPress:"Сброс нажатия (↓)", rtRel:"Сброс отпускания (↑)", cont:"Непрерывный RT", bopt:"Сглаживание дна",
      monTitle:"Монитор свитча", monSub:"Автоматически следит за нажатой клавишей (0x66/0x67).", liveTest:"Тест хода", stop:"Стоп",
      idle:"Ожидание", calibrated:"Откалибрована", uncalibrated:"Не откалибр.",
      kmTitle:"Раскладка", base:"Основной", fn:"Fn-слой", swap2:"Обмен 2", resetKey:"Сброс клав.", resetLayer:"Сброс слоя", combine:"Модиф.:",
      advTitle:"Расширенные функции", advList:"Активные привязки", addPair:"Добавить пару", addDks:"Добавить DKS", addMt:"Добавить Mod-Tap", addTgl:"Добавить Toggle",
      macTitle:"Макросы", macList:"Список", macName:"Название", rec:"Запись", stopRec:"Стоп", macAdd:"Добавить шаг", mouse:"Мышь", macNorm:"Единая пауза (мс)", macBind:"Назначить на клавишу", macSteps:"Шаги",
      ledFx:"Аппаратные эффекты", ledBr:"Яркость", ledSpd:"Скорость", ledRb:"Радуга", perKey:"Поклавишный цвет", perKeySub:"Включите кисть и красьте клавиши выше.",
      brushOn:"Кисть вкл", brushOff:"Кисть выкл", fill:"Заливка:", grad:"Градиент:", themes:"Темы:",
      calTitle:"Калибровка датчиков", calStart:"Начать калибровку", calFinish:"Сохранить и выйти",
      profTitle:"Профили", bkpTitle:"Бэкапы", saveCur:"Сохранить", import:"Импорт", folder:"Папка", refresh:"Обновить", restore:"Восстановить",
      hwTitle:"Параметры клавиатуры", poll:"Частота опроса", sleep:"Таймаут сна", dzTop:"Верхняя мёртвая зона", dzBot:"Нижняя мёртвая зона",
      stab:"Режим стабильности", adap:"Адаптивная калибровка", wake:"Пробуждение любой", resetLbl:"Сброс памяти (0x0F)",
      appTitle:"Приложение", autoBkp:"Автобэкап перед сбросом", tray:"Сворачивать в трей", autostart:"Автозапуск Windows", autoUpd:"Автопроверка обновлений",
      checkUpd:"Проверить", demoMode:"Демо-режим", liveMode:"Реальная USB", diagTitle:"Диагностика и HID", copyRep:"Отчёт", send:"Отправить",
      connecting:"Подключаемся к AK820 MAX HE", connHint:"Подключите клавиатуру кабелем USB (интерфейс 0xFF68).",
      retry:"Повторить", openDemo:"Демо-режим",
      ledQuirk:"Примечание: прошивка v1.06 всегда возвращает RGB белым по 0x13 — выбранный цвет эффекта сохраняется локально и всё равно отправляется при записи.",
      calHint:"Опрашивает все 82 магнитных датчика по кругу (0x64/0x65). На время калибровки печать отключена — нажмите каждую клавишу до упора и сохраните.",
      calClear:"Очистить", lgOk:"Откалибрована", lgUn:"Не откалибр.", lgDr:"Дрейф > 12 ADC",
      calSt:"Статус", calRest:"Покой ADC", calBot:"Дно ADC", calLive:"Текущий ADC", calTrv:"Ход", calDrift:"Дрейф",
      macNew:"+ Новый", macClear:"Очистить", macTap:"+ Клик", macBindBtn:"Привязать", kmFilter:"Поиск клавиш…", profPh:"Название профиля (напр. CS2)",
    },
  };

  const state = {
    lang: "en",
    tab: "actuation",
    connected: false,
    meta: null,
    dump: null,
    limits: { travel: 340, actuation_min: 10, actuation_max: 340, actuation_default: 120, sens_min: 8, sens_max: 340, sens_default: 16, zero_actuation: 150 },
    selected: new Set([34]),
    sensors: new Map(),
    liveKeyId: 34,
    streamMode: "off", // off | sim | calib
    calPackets: 0,
    kmLayer: "base",
    kmMods: 0,
    advMode: "socd",
    advPair1: 49,
    advPair2: 51,
    advSocdMode: 3,
    advDksKey: 64,
    advDks: { points: [16,30,30,16], keys: [0xE1,0x06,0,0], actions: [[2,2,0,0],[0,1,0,0],[0,0,0,0],[0,0,0,0]] },
    advMtKey: 48, advMtHold: 0xE0, advMtTap: 0x29, advMtMs: 200,
    advTglKey: 64, advTglCode: 0xE1,
    macros: [],
    macroNames: [],
    macSel: 0,
    macRec: false,
    brushOn: false,
    brushRgb: [0xE8, 0x5A, 0x1A],
    ledLocalColor: [0xE8, 0x5A, 0x1A],
    ledLocalRainbow: false,
    diagRegion: "info",
    dirty: { rt: false, keys: false, fn: false, dks: false, macros: false, led: false, colors: false, settings: false },
    profiles: [],
    backups: [],
    cfg: { auto_backup: true, close_to_tray: false, check_updates: true, autostart: false },
    version: "0.4.0",
    pendingReset: null,
    spark: new Array(70).fill(0),
    updateInfo: null,
    rawLog: [],
    hasIpc: !!(window.ipc && typeof window.ipc.postMessage === "function"),
  };

  function post(msg) {
    if (state.hasIpc) {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  }

  const $ = (id) => document.getElementById(id);
  const t = (k) => (I18N[state.lang] && I18N[state.lang][k]) || I18N.en[k] || k;
  const u16 = (arr, o) => ((arr[o] || 0) | ((arr[o + 1] || 0) << 8));
  const setU16 = (arr, o, v) => { arr[o] = v & 0xFF; arr[o + 1] = (v >> 8) & 0xFF; };
  const clamp = (v, lo, hi) => Math.max(lo, Math.min(hi, v));
  const hex2 = (n) => n.toString(16).toUpperCase().padStart(2, "0");
  const rgbToHex = (r, g, b) => `#${hex2(r)}${hex2(g)}${hex2(b)}`;
  const hexToRgb = (h) => {
    const c = h.replace("#", "").trim();
    if (!/^[0-9a-fA-F]{6}$/.test(c)) return null;
    return [parseInt(c.slice(0,2),16), parseInt(c.slice(2,4),16), parseInt(c.slice(4,6),16)];
  };

  let toastTimer = null;
  function showToast(text, isErr = false) {
    const el = $("toast");
    el.textContent = text;
    el.className = `toast ${isErr ? "err" : "ok"}`;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.add("hidden"), 2600);
  }

  // ---- Codec helpers matching Rust protocol.rs exactly ----
  function decodeInfo(buf) {
    if (!buf || buf.length < 22) return { fw: "—", marker: 0, macroCap: 4008, sw: 0, tftFrames: 0 };
    const b8 = buf[8], b9 = buf[9];
    const n = (b8 & 0x0F) + 10 * (b8 >> 4) + 100 * b9;
    return {
      fw: `${Math.floor(n / 100)}.${String(n % 100).padStart(2, "0")}`,
      marker: buf[3],
      macroCap: buf[2] + ((buf[3] & 0x7F) << 8),
      sw: buf[20],
      tftFrames: u16(buf, 22),
    };
  }

  function decodeRt(id) {
    const rt = state.dump?.rt || [];
    const o = id * 8;
    const rawAct = u16(rt, o + 2);
    return {
      sw: rt[o] || 0,
      flags: rt[o + 1] || 0,
      act: rawAct === 0 ? state.limits.zero_actuation : rawAct,
      press: u16(rt, o + 4),
      rel: u16(rt, o + 6),
    };
  }

  function writeRtKey(id, patch) {
    const rt = state.dump.rt;
    const o = id * 8;
    const k = { ...decodeRt(id), ...patch };
    const L = state.limits;
    rt[o] = k.sw & 0xFF;
    rt[o + 1] = k.flags & 0x07;
    setU16(rt, o + 2, clamp(Math.round(k.act), L.actuation_min, L.actuation_max));
    setU16(rt, o + 4, k.press === 0 ? 0 : clamp(Math.round(k.press), L.sens_min, L.sens_max));
    setU16(rt, o + 6, k.rel === 0 ? 0 : clamp(Math.round(k.rel), L.sens_min, L.sens_max));
  }

  function decodeBinding(buf, id) {
    const o = id * 4;
    if (!buf || o + 4 > buf.length) return { type: "default" };
    const [k, a, b, c] = [buf[o], buf[o+1], buf[o+2], buf[o+3]];
    if (k === 0) return { type: "default" };
    if (k === 1) return a === 3 ? { type: "wheel", dir: b === 255 ? 255 : 1 } : { type: "mouse", button: b };
    if (k === 2) return { type: "key", mods: a, code: b };
    if (k === 3) return { type: "media", usage: a | (b << 8) };
    if (k === 6) return { type: "macro", index: a, mode: b, repeat: c };
    if (k === 8) return { type: "dks", slot: a };
    if (k === 9) return { type: "mt", hold: a, tap: b, ms: c * 10 };
    if (k === 10) return { type: "tgl", code: a };
    if (k === 11) return { type: "socd", mode: a, key1: b, key2: c };
    if (k === 12) return { type: "rs", key1: b, key2: c };
    return { type: "unknown", bytes: [k,a,b,c] };
  }

  function setBinding(buf, id, b) {
    const o = id * 4;
    let bytes = [0,0,0,0];
    if (b.type === "key") bytes = [2, b.mods & 0xFF, b.code & 0xFF, 0];
    else if (b.type === "media") bytes = [3, b.usage & 0xFF, (b.usage >> 8) & 0xFF, 0];
    else if (b.type === "mouse") bytes = [1, 1, b.button & 0xFF, 0];
    else if (b.type === "wheel") bytes = [1, 3, b.dir, 0];
    else if (b.type === "macro") bytes = [6, b.index, b.mode, b.mode === 1 ? clamp(b.repeat, 1, 255) : 0];
    else if (b.type === "dks") bytes = [8, b.slot, 0, 0];
    else if (b.type === "mt") bytes = [9, b.hold, b.tap, clamp(Math.round(b.ms / 10), 1, 255)];
    else if (b.type === "tgl") bytes = [10, b.code, 0, 0];
    else if (b.type === "socd") bytes = [11, b.mode, b.key1, b.key2];
    else if (b.type === "rs") bytes = [12, 0, b.key1, b.key2];
    buf[o] = bytes[0]; buf[o+1] = bytes[1]; buf[o+2] = bytes[2]; buf[o+3] = bytes[3];
  }

  function bindingLabel(b) {
    if (b.type === "default") return null;
    if (b.type === "key") {
      const m = MOD_MASKS.filter(([,bit]) => b.mods & bit).map(([n]) => n.replace("L-",""));
      if (b.code) m.push(HID_NAMES.get(b.code) || hex2(b.code));
      return m.join("+") || "None";
    }
    if (b.type === "media") return MEDIA_NAMES.get(b.usage) || `M:${b.usage.toString(16)}`;
    if (b.type === "mouse") return MOUSE_NAMES.get(b.button) || `Btn${b.button}`;
    if (b.type === "wheel") return b.dir === 1 ? "Whl↑" : "Whl↓";
    if (b.type === "macro") return `M${b.index + 1}`;
    if (b.type === "dks") return "DKS";
    if (b.type === "mt") return `MT`;
    if (b.type === "tgl") return `TGL`;
    if (b.type === "socd") return "SOCD";
    if (b.type === "rs") return "RS";
    return "?";
  }

  function decodeMacrosFromDump(buf) {
    const out = [];
    for (let i = 0; i < MACRO_MAX; i++) {
      const p = i * 4;
      const addr = (buf[p] | (buf[p+1]<<8) | (buf[p+2]<<16) | (buf[p+3]<<24)) >>> 0;
      if (!addr || addr + 4 > buf.length) break;
      const count = Math.floor(u16(buf, addr) / 2);
      const evts = [];
      for (let r = 0; r < count; r++) {
        const o = addr + 4 + r * 4;
        if (o + 4 > buf.length) break;
        const fl = buf[o + 3];
        evts.push({ delay: u16(buf, o), code: buf[o+2], down: !!(fl & 0x80), mouse: !(fl & 0x20) });
      }
      out.push(evts);
    }
    return out;
  }

  function encodeMacrosToDump(macros) {
    const out = new Array(MACRO_REGION).fill(0);
    let addr = 400;
    for (let i = 0; i < macros.length; i++) {
      out[i*4] = addr & 0xFF; out[i*4+1] = (addr>>8)&0xFF; out[i*4+2] = (addr>>16)&0xFF; out[i*4+3] = (addr>>24)&0xFF;
      setU16(out, addr, macros[i].length * 2);
      for (let r = 0; r < macros[i].length; r++) {
        const e = macros[i][r];
        const o = addr + 4 + r * 4;
        setU16(out, o, clamp(e.delay, 0, 65535));
        out[o + 2] = e.code & 0xFF;
        out[o + 3] = (e.down ? 0x80 : 0) | (e.mouse ? 0x10 : 0x30);
      }
      addr += 4 + macros[i].length * 4;
    }
    return out;
  }

  function macroBytesUsed(macros) {
    return 400 + macros.reduce((n, m) => n + 4 + m.length * 4, 0);
  }

  function getSelectedIds() {
    return state.selected.size ? Array.from(state.selected) : ALL_IDS.slice();
  }
  function primaryKeyId() {
    if (state.selected.size) return state.selected.values().next().value;
    return 34;
  }

  // ---- Build physical keyboard DOM once ----
  const keyEls = new Map();
  function buildKeyboard() {
    const plate = $("keyboard-plate");
    plate.innerHTML = "";
    for (const k of KEYS) {
      const el = document.createElement("div");
      el.className = `keycap${k.isMod ? " is-mod" : ""}${k.label.length >= 4 ? " is-long" : ""}`;
      el.dataset.id = k.id;
      el.style.left = `${(k.x / BOARD_W) * 100}%`;
      el.style.top = `${(k.y / BOARD_H) * 100}%`;
      el.style.width = `${(k.w / BOARD_W) * 100}%`;
      el.style.height = `${(1 / BOARD_H) * 100}%`;

      const body = document.createElement("div");
      body.className = "keycap-body";
      const lbl = document.createElement("span");
      lbl.className = "keycap-lbl";
      lbl.textContent = k.label;
      const sub = document.createElement("span");
      sub.className = "keycap-sub";
      const dot = document.createElement("i");
      dot.className = "keycap-dot hidden";
      const depth = document.createElement("div");
      depth.className = "keycap-depth hidden";
      const depthFill = document.createElement("i");
      depth.appendChild(depthFill);

      body.append(dot, lbl, sub, depth);
      el.appendChild(body);
      plate.appendChild(el);
      keyEls.set(k.id, { el, body, lbl, sub, dot, depth, depthFill, key: k });
    }

    // Smooth click + shift/ctrl multi-select + drag lasso + brush paint
    let dragStart = null;
    let didDrag = false;
    let painting = false;
    const chassis = $("keyboard-chassis");
    const lasso = $("lasso");

    plate.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      const cap = e.target.closest(".keycap");
      if (state.tab === "lighting" && state.brushOn) {
        painting = true;
        if (cap) paintKey(+cap.dataset.id);
        return;
      }
      const r = chassis.getBoundingClientRect();
      dragStart = { x: e.clientX - r.left, y: e.clientY - r.top, capId: cap ? +cap.dataset.id : null };
      didDrag = false;
    });

    window.addEventListener("pointermove", (e) => {
      if (painting) {
        const el = document.elementFromPoint(e.clientX, e.clientY);
        const cap = el?.closest(".keycap");
        if (cap) paintKey(+cap.dataset.id);
        return;
      }
      if (!dragStart) return;
      const r = chassis.getBoundingClientRect();
      const cx = e.clientX - r.left, cy = e.clientY - r.top;
      if (Math.hypot(cx - dragStart.x, cy - dragStart.y) > 7) {
        didDrag = true;
        lasso.classList.remove("hidden");
        lasso.style.left = `${Math.min(dragStart.x, cx)}px`;
        lasso.style.top = `${Math.min(dragStart.y, cy)}px`;
        lasso.style.width = `${Math.abs(cx - dragStart.x)}px`;
        lasso.style.height = `${Math.abs(cy - dragStart.y)}px`;
      }
    });

    window.addEventListener("pointerup", (e) => {
      if (painting) { painting = false; return; }
      if (!dragStart) return;
      if (didDrag) {
        const lr = lasso.getBoundingClientRect();
        if (!e.ctrlKey && !e.shiftKey && !e.metaKey) state.selected.clear();
        for (const [id, entry] of keyEls) {
          const kr = entry.el.getBoundingClientRect();
          if (kr.right > lr.left && kr.left < lr.right && kr.bottom > lr.top && kr.top < lr.bottom) {
            state.selected.add(id);
          }
        }
        lasso.classList.add("hidden");
      } else if (dragStart.capId !== null) {
        const id = dragStart.capId;
        if (e.ctrlKey || e.metaKey) {
          if (state.selected.has(id)) state.selected.delete(id);
          else state.selected.add(id);
        } else if (e.shiftKey) {
          state.selected.add(id);
        } else {
          state.selected.clear();
          state.selected.add(id);
          state.liveKeyId = id;
        }
      }
      dragStart = null;
      didDrag = false;
      renderAll();
    });
  }

  function paintKey(id) {
    if (!state.dump || id >= 126) return;
    if (state.dump.led[0] !== CUSTOM_FX) {
      state.dump.led[0] = CUSTOM_FX;
      state.dirty.led = true;
    }
    const o = id * 4;
    state.dump.colors[o] = id;
    state.dump.colors[o + 1] = state.brushRgb[0];
    state.dump.colors[o + 2] = state.brushRgb[1];
    state.dump.colors[o + 3] = state.brushRgb[2];
    state.dirty.colors = true;
    updateSaveButtons();
    renderBoardVisuals(performance.now() / 1000);
  }

  // ---- HSV for smooth lighting preview ----
  function hsvRgb(h, s, v) {
    h = ((h % 1) + 1) % 1 * 6;
    const i = Math.floor(h), f = h - i;
    const p = v*(1-s), q = v*(1-s*f), t = v*(1-s*(1-f));
    const map = [[v,t,p],[q,v,p],[p,v,t],[p,q,v],[t,p,v],[v,p,q]][i];
    return [Math.round(map[0]*255), Math.round(map[1]*255), Math.round(map[2]*255)];
  }

  function previewRgb(key, timeSec) {
    const led = state.dump.led;
    const fx = led[0];
    const br = clamp(led[9] || 5, 1, 5) / 5;
    const spd = 0.4 + clamp(led[10] || 3, 1, 5) * 0.38;
    const dir = led[11] ? -1 : 1;
    const tt = timeSec * spd;
    const nx = key.x / BOARD_W, ny = key.y / BOARD_H;
    const base = state.ledLocalColor;
    const rb = state.ledLocalRainbow;
    let rgb = base;
    if (fx === 0x00) rgb = [0,0,0];
    else if (fx === CUSTOM_FX || fx === 0x14) {
      const o = key.id * 4;
      rgb = [state.dump.colors[o+1]||0, state.dump.colors[o+2]||0, state.dump.colors[o+3]||0];
    } else if (fx === 0x08 || fx === 0x06) {
      rgb = hsvRgb(tt * 0.22 + (fx === 0x06 ? nx * 0.35 + ny * 0.2 : 0), 0.78, 1);
    } else if (fx === 0x0B || fx === 0x10) {
      if (rb) rgb = hsvRgb(nx * 0.85 - dir * tt * 0.3 + ny * 0.1, 0.78, 1);
      else {
        const w = 0.2 + 0.8 * Math.pow(Math.sin(nx * 6 - dir * tt * 2.2) * 0.5 + 0.5, 1.5);
        rgb = [base[0]*w, base[1]*w, base[2]*w];
      }
    } else if (fx === 0x07) {
      const w = Math.sin(tt * 1.4) * 0.5 + 0.5;
      rgb = rb ? hsvRgb(tt * 0.1, 0.78, w) : [base[0]*w, base[1]*w, base[2]*w];
    } else if (fx !== 0x01) {
      const w = Math.pow(Math.sin((nx * 5 + ny * 3 - dir * tt * 2.0)) * 0.5 + 0.5, 2);
      rgb = rb ? hsvRgb(nx * 0.5 + ny * 0.4 - tt * 0.18, 0.78, 0.25 + 0.75 * w) : [base[0]*w, base[1]*w, base[2]*w];
    }
    return [Math.round(rgb[0]*br), Math.round(rgb[1]*br), Math.round(rgb[2]*br)];
  }

  function renderBoardVisuals(timeSec = 0) {
    if (!state.dump) return;
    const isLight = state.tab === "lighting";
    const isCal = state.tab === "calibration";
    const isKm = state.tab === "keymap";
    const isAdv = state.tab === "advanced";
    const isAct = state.tab === "actuation";

    for (const [id, entry] of keyEls) {
      const { el, body, lbl, sub, dot, depth, depthFill, key } = entry;
      el.className = `keycap${key.isMod ? " is-mod" : ""}${key.label.length >= 4 ? " is-long" : ""}`;
      body.style.background = "";
      body.style.borderColor = "";
      lbl.style.color = "";
      sub.style.color = "";
      dot.classList.add("hidden");
      depth.classList.add("hidden");

      if (state.selected.has(id)) el.classList.add("selected");
      const sample = state.sensors.get(id);
      if (sample && sample.travel > 12) el.classList.add("pressed");

      if (isAct) {
        const rt = decodeRt(id);
        sub.textContent = (rt.act / 100).toFixed(2);
        if (rt.press > 0 && rt.rel > 0) dot.classList.remove("hidden");
        if (sample && sample.travel > 5) {
          depth.classList.remove("hidden");
          depthFill.style.width = `${clamp(sample.travel / state.limits.travel, 0, 1) * 100}%`;
        }
      } else if (isKm || isAdv) {
        const buf = isKm && state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys;
        const b = decodeBinding(buf, id);
        if (b.type !== "default" && (!isAdv || ["socd","rs","dks","mt","tgl"].includes(b.type))) {
          sub.textContent = bindingLabel(b) || "";
          if (["socd","rs","dks","mt","tgl"].includes(b.type)) el.classList.add(`adv-${b.type}`);
          else dot.classList.remove("hidden");
        } else {
          sub.textContent = "";
        }
      } else if (isLight) {
        sub.textContent = "";
        const [r, g, b] = previewRgb(key, timeSec);
        body.style.background = `linear-gradient(180deg, rgba(${r},${g},${b},0.65) 0%, rgba(${r},${g},${b},0.85) 100%)`;
        body.style.borderColor = `rgba(${r},${g},${b},0.9)`;
        const lum = r * 0.299 + g * 0.587 + b * 0.114;
        lbl.style.color = lum > 155 ? "#1A1A18" : "#F8F7F4";
      } else if (isCal) {
        if (sample) {
          const drift = Math.abs(sample.rest_adc - sample.live_adc);
          if (!sample.calibrated) el.classList.add("cal-warn");
          else if (sample.travel === 0 && drift > 12) el.classList.add("cal-bad");
          else el.classList.add("cal-ok");
          sub.textContent = sample.travel > 0 ? (sample.travel / 100).toFixed(2) : String(sample.live_adc);
          if (sample.travel > 5) {
            depth.classList.remove("hidden");
            depthFill.style.width = `${clamp(sample.travel / state.limits.travel, 0, 1) * 100}%`;
          }
        } else {
          sub.textContent = "—";
        }
      }
    }

    const selRead = $("selection-readout");
    if (state.selected.size === 0) selRead.textContent = state.lang === "ru" ? "Все 82 клавиши" : "All 82 keys";
    else if (state.selected.size === 1) {
      const id = primaryKeyId();
      selRead.textContent = `${KEY_BY_ID.get(id)?.label || "?"} · id ${id}`;
    } else selRead.textContent = `${state.selected.size} ${state.lang === "ru" ? "выбрано" : "selected"}`;
  }

  // ---- Render switch cutaway + live sparkline ----
  function renderSwitchMonitor() {
    if (!state.dump) return;
    const keyId = state.streamMode === "sim" ? state.liveKeyId : primaryKeyId();
    const k = KEY_BY_ID.get(keyId) || KEYS[32];
    const rt = decodeRt(keyId);
    const s = state.sensors.get(keyId);
    const maxMm = state.limits.travel / 100;
    const mm = s ? s.travel / 100 : 0;
    const frac = clamp(mm / maxMm, 0, 1);

    // Move plunger vertically up to 44px max travel inside cutaway
    const dy = frac * 44;
    $("svg-plunger").setAttribute("transform", `translate(0, ${dy.toFixed(2)})`);
    $("svg-cap-label").textContent = k.label;

    // Compress spring coils smoothly
    const topY = 112 + dy * 0.85;
    const botY = 168;
    const coils = 5;
    let d = `M109 ${topY.toFixed(1)}`;
    for (let i = 1; i <= coils; i++) {
      const y = topY + ((botY - topY) * i) / (coils + 0.5);
      const x = i % 2 === 1 ? 120 : 98;
      d += ` L${x} ${y.toFixed(1)}`;
    }
    d += ` L109 ${botY}`;
    $("svg-spring").setAttribute("d", d);

    // Actuation threshold marker (mapped across 30..160)
    const actFrac = clamp((rt.act / 100) / maxMm, 0, 1);
    const actY = 30 + actFrac * 130;
    $("svg-act-marker").setAttribute("transform", `translate(0, ${(actY - 40).toFixed(1)})`);
    $("svg-act-text").textContent = (rt.act / 100).toFixed(2);

    $("mon-mm").textContent = mm.toFixed(2);
    $("mon-key").textContent = k.label;
    $("mon-state").textContent = !s ? t("idle") : s.calibrated ? t("calibrated") : t("uncalibrated");
    $("mon-rest").textContent = s ? s.rest_adc : "—";
    $("mon-bot").textContent = s ? s.bottom_adc : "—";
    $("mon-live").textContent = s ? s.live_adc : "—";
    $("mon-drift").textContent = s ? `${s.rest_adc - s.live_adc >= 0 ? "+" : ""}${s.rest_adc - s.live_adc}` : "—";

    const btn = $("btn-stream-toggle");
    btn.textContent = state.streamMode === "sim" ? t("stop") : t("liveTest");
    btn.classList.toggle("btn-primary", state.streamMode === "sim");
    btn.classList.toggle("dirty", state.streamMode === "sim");

    // Draw sparkline
    const cv = $("sparkline");
    const ctx = cv.getContext("2d");
    const w = cv.width, h = cv.height;
    ctx.clearRect(0, 0, w, h);
    // Actuation dashed reference
    const ay = 4 + (rt.act / 100 / maxMm) * (h - 8);
    ctx.strokeStyle = "rgba(232,90,26,0.45)";
    ctx.setLineDash([3, 3]);
    ctx.beginPath(); ctx.moveTo(0, ay); ctx.lineTo(w, ay); ctx.stroke();
    ctx.setLineDash([]);
    // Trace
    ctx.strokeStyle = "#1A1A18";
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    state.spark.forEach((val, idx) => {
      const x = (idx / (state.spark.length - 1)) * w;
      const y = 4 + clamp(val / maxMm, 0, 1) * (h - 8);
      if (idx === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
    });
    ctx.stroke();
  }

  function updateSaveButtons() {
    const map = [
      ["btn-save-rt", state.dirty.rt, "actuation"],
      ["btn-save-km", state.dirty.keys || state.dirty.fn, "keymap"],
      ["btn-save-adv", state.dirty.dks || state.dirty.keys, "advanced"],
      ["btn-save-mac", state.dirty.macros, "macros"],
      ["btn-save-led", state.dirty.led || state.dirty.colors, "lighting"],
      ["btn-save-settings", state.dirty.settings, "system"],
    ];
    for (const [btnId, isDirty, tabName] of map) {
      const btn = $(btnId);
      if (btn) {
        btn.classList.toggle("dirty", isDirty);
        btn.textContent = isDirty ? t("save") : t("saved");
      }
      const tabBtn = document.querySelector(`.tab[data-tab="${tabName}"]`);
      if (tabBtn) tabBtn.classList.toggle("dirty", isDirty);
    }
  }

  function renderActuation() {
    const id = primaryKeyId();
    const rt = decodeRt(id);
    const L = state.limits;
    $("lbl-act-scope").textContent = state.selected.size === 0 ? (state.lang === "ru" ? "Все 82 клавиши" : "All 82 keys")
      : state.selected.size === 1 ? `${KEY_BY_ID.get(id)?.label} · id ${id}` : `${state.selected.size} keys`;
    const actEl = $("slider-act"); actEl.min = L.actuation_min; actEl.max = L.actuation_max; actEl.value = rt.act;
    $("val-act").textContent = `${(rt.act / 100).toFixed(2)} mm`;
    const rtOn = rt.press > 0 && rt.rel > 0;
    $("chk-rt").checked = rtOn;
    const pr = $("slider-press"); pr.min = L.sens_min; pr.max = L.sens_max; pr.value = Math.max(L.sens_min, rt.press); pr.disabled = !rtOn;
    const rl = $("slider-rel"); rl.min = L.sens_min; rl.max = L.sens_max; rl.value = Math.max(L.sens_min, rt.rel); rl.disabled = !rtOn;
    $("val-press").textContent = rtOn ? `${(rt.press / 100).toFixed(2)} mm` : "—";
    $("val-rel").textContent = rtOn ? `${(rt.rel / 100).toFixed(2)} mm` : "—";
    $("chk-cont").checked = !!(rt.flags & 1);
    $("chk-bopt").checked = !!(rt.flags & 2);
    $("chk-ramp").checked = !!(rt.flags & 4);
    $("num-sw").value = rt.sw;
    renderSwitchMonitor();
  }

  function renderKeymap() {
    const buf = state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys;
    $("km-base").classList.toggle("active", state.kmLayer === "base");
    $("km-fn").classList.toggle("active", state.kmLayer === "fn");
    $("km-fn-warn").classList.toggle("hidden", state.kmLayer !== "fn");
    const id = primaryKeyId();
    const cur = decodeBinding(buf, id);
    $("km-current").textContent = `${KEY_BY_ID.get(id)?.label || "?"} → ${bindingLabel(cur) || (state.lang === "ru" ? "По умолчанию" : "Default")}`;
    $("btn-km-swap").disabled = state.selected.size !== 2;

    const modHost = $("km-mods");
    modHost.innerHTML = `<span class="field-lbl">${t("combine")}</span>`;
    for (const [label, bit] of MOD_MASKS) {
      const btn = document.createElement("button");
      btn.className = `chip${state.kmMods & bit ? " active" : ""}`;
      btn.textContent = label;
      btn.onclick = () => { state.kmMods ^= bit; renderKeymap(); };
      modHost.appendChild(btn);
    }

    const q = $("km-search").value.trim().toLowerCase();
    const picker = $("km-picker");
    picker.innerHTML = "";
    const sections = [
      ["Keys", SINGLE_HID, "key"],
      ["Media", MEDIA_KEYS, "media"],
      ["Mouse", MOUSE_KEYS, "mouse"],
      ["Wheel", WHEEL_KEYS, "wheel"],
    ];
    for (const [name, list, kind] of sections) {
      const filt = list.filter(([l]) => !q || l.toLowerCase().includes(q));
      if (!filt.length) continue;
      const g = document.createElement("div");
      g.innerHTML = `<div class="picker-group-lbl">${name}</div>`;
      const row = document.createElement("div"); row.className = "picker-keys";
      for (const [label, code] of filt) {
        const b = document.createElement("button");
        b.className = "chip";
        b.textContent = label;
        b.onclick = () => {
          const targetBuf = state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys;
          const bind = kind === "key" ? { type: "key", mods: state.kmMods, code }
            : kind === "media" ? { type: "media", usage: code }
            : kind === "mouse" ? { type: "mouse", button: code }
            : { type: "wheel", dir: code };
          for (const tid of getSelectedIds()) setBinding(targetBuf, tid, bind);
          state.dirty[state.kmLayer === "fn" ? "fn" : "keys"] = true;
          updateSaveButtons(); renderKeymap(); renderBoardVisuals(performance.now()/1000);
        };
        row.appendChild(b);
      }
      g.appendChild(row);
      picker.appendChild(g);
    }
  }

  function listAdvancedEntries() {
    const out = [], seen = new Set();
    for (const k of KEYS) {
      if (seen.has(k.id)) continue;
      const b = decodeBinding(state.dump.keys, k.id);
      if (!["socd","rs","dks","mt","tgl"].includes(b.type)) continue;
      const ids = [k.id];
      if (b.type === "socd" || b.type === "rs") {
        const o = k.id * 4;
        const enc = state.dump.keys.slice(o, o + 4);
        for (const other of KEYS) {
          if (other.id !== k.id && !seen.has(other.id)) {
            const oo = other.id * 4;
            if (enc.every((v, idx) => state.dump.keys[oo + idx] === v)) { ids.push(other.id); break; }
          }
        }
      }
      ids.forEach(i => seen.add(i));
      out.push({ ids, b });
    }
    return out;
  }

  function clearAdvancedFor(ids) {
    const entries = listAdvancedEntries();
    const toClear = new Set(ids);
    for (const id of ids) {
      for (const e of entries) {
        if (e.ids.includes(id)) {
          if (e.b.type === "dks") {
            const o = e.b.slot * 16;
            for (let i = 0; i < 16; i++) state.dump.dks[o + i] = 0;
          }
          e.ids.forEach(x => toClear.add(x));
        }
      }
    }
    for (const id of toClear) setBinding(state.dump.keys, id, { type: "default" });
  }

  function renderAdvanced() {
    document.querySelectorAll("#adv-modes .chip").forEach(c => c.classList.toggle("active", c.dataset.adv === state.advMode));
    const entries = listAdvancedEntries();
    $("adv-count").textContent = `${entries.length} / ${MAX_ADV}`;
    const ed = $("adv-editor");
    const keyOpts = (sel) => KEYS.filter(k => k.hid !== 0).map(k => `<option value="${k.id}"${k.id === sel ? " selected" : ""}>${k.label} (${k.id})</option>`).join("");
    const hidOpts = (sel) => `<option value="0">—</option>` + SINGLE_HID.map(([l,c]) => `<option value="${c}"${c === sel ? " selected" : ""}>${l}</option>`).join("");

    if (state.advMode === "socd" || state.advMode === "rs") {
      const isSocd = state.advMode === "socd";
      ed.innerHTML = `
        <div class="inline-row wrap mt4">
          <label class="field-lbl">Key 1</label><select id="adv-k1" class="input">${keyOpts(state.advPair1)}</select>
          <label class="field-lbl">Key 2</label><select id="adv-k2" class="input">${keyOpts(state.advPair2)}</select>
        </div>
        ${isSocd ? `<div class="stack-toggles mt10">
          ${[[3,"Last input wins"],[1,"Key 1 priority"],[2,"Key 2 priority"],[4,"Neutral"]].map(([v,lbl]) =>
            `<label class="check-inline"><input type="radio" name="socdm" value="${v}"${state.advSocdMode===v?" checked":""}/><span>${lbl}</span></label>`).join("")}
        </div>` : `<p class="hint mt8">Monitors both keys and outputs whichever is pressed deeper.</p>`}
        <button class="btn btn-solid mt10" id="btn-adv-add">${t("addPair")}</button>`;
      $("adv-k1").onchange = e => state.advPair1 = +e.target.value;
      $("adv-k2").onchange = e => state.advPair2 = +e.target.value;
      if (isSocd) ed.querySelectorAll('input[name="socdm"]').forEach(r => r.onchange = () => state.advSocdMode = +r.value);
      $("btn-adv-add").onclick = () => {
        if (state.advPair1 === state.advPair2) return showToast("Pick two different keys", true);
        clearAdvancedFor([state.advPair1, state.advPair2]);
        const h1 = KEY_BY_ID.get(state.advPair1)?.hid || 0, h2 = KEY_BY_ID.get(state.advPair2)?.hid || 0;
        const bind = isSocd ? { type: "socd", mode: state.advSocdMode, key1: h1, key2: h2 } : { type: "rs", key1: h1, key2: h2 };
        setBinding(state.dump.keys, state.advPair1, bind);
        setBinding(state.dump.keys, state.advPair2, bind);
        state.dirty.keys = true; state.dirty.dks = true;
        updateSaveButtons(); renderAdvanced(); renderBoardVisuals();
      };
    } else if (state.advMode === "dks") {
      ed.innerHTML = `
        <div class="inline-row"><label class="field-lbl">Key</label><select id="dks-phys" class="input">${keyOpts(state.advDksKey)}</select></div>
        <div class="inline-row wrap mt8">${["↓ Press","Bottom","↑ Lift","Release"].map((s,i)=>`<label class="sub">${s}<br><input type="number" step="0.1" min="0.1" max="3.4" value="${(state.advDks.points[i]/10).toFixed(1)}" class="input mono w64 dks-pt" data-i="${i}"/></label>`).join("")}</div>
        <table class="dks-table"><thead><tr><th>Key</th><th>↓</th><th>Bot</th><th>↑</th><th>Rel</th></tr></thead><tbody>
        ${[0,1,2,3].map(m => `<tr><td><select class="input dks-k" data-m="${m}">${hidOpts(state.advDks.keys[m])}</select></td>
          ${[0,1,2,3].map(j => {
            const v = state.advDks.actions[m][j];
            return `<td><button class="dks-cell ${v===1?"tap":v===2?"hold":""}" data-m="${m}" data-j="${j}">${v===1?"TAP":v===2?"HOLD":"—"}</button></td>`;
          }).join("")}</tr>`).join("")}
        </tbody></table>
        <button class="btn btn-solid mt10" id="btn-adv-add">${t("addDks")}</button>`;
      $("dks-phys").onchange = e => state.advDksKey = +e.target.value;
      ed.querySelectorAll(".dks-pt").forEach(i => i.onchange = () => state.advDks.points[+i.dataset.i] = clamp(Math.round(+i.value * 10), 1, 34));
      ed.querySelectorAll(".dks-k").forEach(s => s.onchange = () => state.advDks.keys[+s.dataset.m] = +s.value);
      ed.querySelectorAll(".dks-cell").forEach(b => b.onclick = () => {
        const m = +b.dataset.m, j = +b.dataset.j;
        const cur = state.advDks.actions[m][j];
        state.advDks.actions[m][j] = cur === 0 ? 1 : (cur === 1 && j < 3 ? 2 : 0);
        renderAdvanced();
      });
      $("btn-adv-add").onclick = () => {
        clearAdvancedFor([state.advDksKey]);
        let slot = 0;
        for (let s = 1; s < 64; s++) {
          const o = s * 16;
          if (!state.dump.dks.slice(o, o + 4).some(v => v !== 0)) { slot = s; break; }
        }
        if (!slot) return showToast("All DKS slots used", true);
        const o = slot * 16;
        for (let i = 0; i < 16; i++) state.dump.dks[o + i] = 0;
        state.advDks.points.forEach((pt, i) => state.dump.dks[o + i] = clamp(pt, 1, 34));
        state.advDks.keys.forEach((k, i) => state.dump.dks[o + 5 + i * 2] = k);
        for (let m = 0; m < 4; m++) {
          if (!state.advDks.keys[m]) continue;
          for (let j = 0; j < 4; j++) {
            const a = state.advDks.actions[m][j];
            if (a === 2 && j < 3) state.dump.dks[o + 12 + j] |= (1 << (m + 4));
            else if (a !== 0) state.dump.dks[o + 12 + j] |= (1 << m);
          }
        }
        setBinding(state.dump.keys, state.advDksKey, { type: "dks", slot });
        state.dirty.keys = true; state.dirty.dks = true;
        updateSaveButtons(); renderAdvanced(); renderBoardVisuals();
      };
    } else if (state.advMode === "mt") {
      ed.innerHTML = `
        <div class="inline-row wrap"><label class="field-lbl">Key</label><select id="mt-phys" class="input">${keyOpts(state.advMtKey)}</select>
        <label class="field-lbl">Hold</label><select id="mt-hold" class="input">${hidOpts(state.advMtHold)}</select>
        <label class="field-lbl">Tap</label><select id="mt-tap" class="input">${hidOpts(state.advMtTap)}</select></div>
        <div class="control-row mt10"><div class="control-meta"><label>Hold delay</label><span class="val mono" id="mt-ms-v">${state.advMtMs} ms</span></div>
        <input type="range" id="mt-ms" min="10" max="1000" step="10" value="${state.advMtMs}" /></div>
        <button class="btn btn-solid mt8" id="btn-adv-add">${t("addMt")}</button>`;
      $("mt-phys").onchange = e => state.advMtKey = +e.target.value;
      $("mt-hold").onchange = e => state.advMtHold = +e.target.value;
      $("mt-tap").onchange = e => state.advMtTap = +e.target.value;
      $("mt-ms").oninput = e => { state.advMtMs = +e.target.value; $("mt-ms-v").textContent = `${state.advMtMs} ms`; };
      $("btn-adv-add").onclick = () => {
        clearAdvancedFor([state.advMtKey]);
        setBinding(state.dump.keys, state.advMtKey, { type: "mt", hold: state.advMtHold, tap: state.advMtTap, ms: state.advMtMs });
        state.dirty.keys = true; updateSaveButtons(); renderAdvanced(); renderBoardVisuals();
      };
    } else {
      ed.innerHTML = `
        <div class="inline-row wrap"><label class="field-lbl">Key</label><select id="tgl-phys" class="input">${keyOpts(state.advTglKey)}</select>
        <label class="field-lbl">Output</label><select id="tgl-code" class="input">${hidOpts(state.advTglCode)}</select></div>
        <button class="btn btn-solid mt10" id="btn-adv-add">${t("addTgl")}</button>`;
      $("tgl-phys").onchange = e => state.advTglKey = +e.target.value;
      $("tgl-code").onchange = e => state.advTglCode = +e.target.value;
      $("btn-adv-add").onclick = () => {
        clearAdvancedFor([state.advTglKey]);
        setBinding(state.dump.keys, state.advTglKey, { type: "tgl", code: state.advTglCode });
        state.dirty.keys = true; updateSaveButtons(); renderAdvanced(); renderBoardVisuals();
      };
    }

    const list = $("adv-list");
    list.innerHTML = entries.length ? "" : `<div class="sub">${state.lang==="ru"?"Пока нет привязок.":"No advanced bindings."}</div>`;
    for (const e of entries) {
      const row = document.createElement("div"); row.className = "list-item";
      const kStr = e.ids.map(i => KEY_BY_ID.get(i)?.label || i).join(" ↔ ");
      const desc = e.b.type === "socd" ? `SOCD mode ${e.b.mode}` : e.b.type === "rs" ? "Rappy Snappy"
        : e.b.type === "dks" ? `DKS slot ${e.b.slot}` : e.b.type === "mt" ? `MT ${HID_NAMES.get(e.b.hold)||""}/${HID_NAMES.get(e.b.tap)||""} ${e.b.ms}ms`
        : `TGL ${HID_NAMES.get(e.b.code)||""}`;
      row.innerHTML = `<div><strong>${kStr}</strong> <span class="meta mono">${desc}</span></div>`;
      const del = document.createElement("button"); del.className = "chip"; del.textContent = t("remove");
      del.onclick = () => { clearAdvancedFor(e.ids); state.dirty.keys = true; state.dirty.dks = true; updateSaveButtons(); renderAdvanced(); renderBoardVisuals(); };
      row.appendChild(del);
      list.appendChild(row);
    }
  }

  function renderMacros() {
    const info = decodeInfo(state.dump.info);
    const cap = Math.min(info.macroCap || MACRO_REGION, MACRO_REGION);
    const used = macroBytesUsed(state.macros);
    $("mac-mem-fill").style.width = `${clamp(used / cap, 0, 1) * 100}%`;
    $("mac-mem-text").textContent = `${used} / ${cap} B · ${state.macros.length}/${MACRO_MAX}`;

    const list = $("mac-list"); list.innerHTML = "";
    state.macros.forEach((m, i) => {
      const name = state.macroNames[i] || `Macro #${i+1}`;
      const row = document.createElement("div");
      row.className = `list-item${state.macSel === i ? " active" : ""}`;
      row.innerHTML = `<span style="cursor:pointer;flex:1">M${i+1} · ${name} <span class="meta mono">(${m.length})</span></span>`;
      row.firstChild.onclick = () => { state.macSel = i; renderMacros(); };
      const del = document.createElement("button"); del.className = "chip"; del.textContent = "×";
      del.onclick = () => {
        state.macros.splice(i, 1); state.macroNames.splice(i, 1);
        for (const k of KEYS) {
          const b = decodeBinding(state.dump.keys, k.id);
          if (b.type === "macro") {
            if (b.index === i) setBinding(state.dump.keys, k.id, { type: "default" });
            else if (b.index > i) setBinding(state.dump.keys, k.id, { ...b, index: b.index - 1 });
          }
        }
        if (state.macSel >= state.macros.length) state.macSel = Math.max(0, state.macros.length - 1);
        state.dirty.macros = true; state.dirty.keys = true; updateSaveButtons(); renderMacros();
      };
      row.appendChild(del);
      list.appendChild(row);
    });

    const cur = state.macros[state.macSel];
    $("mac-name-input").value = state.macroNames[state.macSel] || "";
    $("btn-mac-rec").textContent = state.macRec ? t("stopRec") : t("rec");
    $("btn-mac-rec").classList.toggle("btn-danger", state.macRec);
    const sel = $("mac-add-code");
    const isM = $("mac-add-mouse").checked;
    sel.innerHTML = (isM ? MOUSE_KEYS : SINGLE_HID).map(([l,c]) => `<option value="${c}">${l}</option>`).join("");
    $("mac-bind-rep").classList.toggle("hidden", $("mac-bind-mode").value !== "1");

    const evHost = $("mac-events"); evHost.innerHTML = "";
    if (cur) {
      cur.forEach((e, idx) => {
        const lbl = e.mouse ? (MOUSE_NAMES.get(e.code) || `Btn${e.code}`) : (HID_NAMES.get(e.code) || hex2(e.code));
        const row = document.createElement("div"); row.className = "list-item";
        row.innerHTML = `<span class="mono">${idx} ${e.down?"↓":"↑"} <b>${lbl}</b></span>`;
        const right = document.createElement("div"); right.className = "inline-row";
        const dIn = document.createElement("input"); dIn.type = "number"; dIn.value = e.delay; dIn.className = "input mono w64";
        dIn.onchange = () => { e.delay = clamp(+dIn.value, 0, 65535); state.dirty.macros = true; updateSaveButtons(); };
        const rm = document.createElement("button"); rm.className = "chip"; rm.textContent = "×";
        rm.onclick = () => { cur.splice(idx, 1); state.dirty.macros = true; updateSaveButtons(); renderMacros(); };
        right.append(dIn, rm); row.appendChild(right); evHost.appendChild(row);
      });
    }
  }

  function renderLighting() {
    const led = state.dump.led;
    const fxId = led[0] === 0x14 ? CUSTOM_FX : led[0];
    const grid = $("fx-grid"); grid.innerHTML = "";
    for (const fx of EFFECTS) {
      const b = document.createElement("button");
      b.className = `fx-btn${fxId === fx.id ? " active" : ""}`;
      b.textContent = state.lang === "ru" ? fx.ru : fx.en;
      b.onclick = () => {
        led[0] = fx.id;
        state.brushOn = fx.id === CUSTOM_FX;
        state.dirty.led = true;
        updateSaveButtons(); renderLighting();
      };
      grid.appendChild(b);
    }
    const def = EFFECTS.find(e => e.id === fxId) || EFFECTS[1];
    $("slider-br").value = clamp(led[9] || 5, 1, 5);
    $("val-br").textContent = `${clamp(led[9] || 5, 1, 5)} / 5`;
    $("row-led-spd").classList.toggle("hidden", !def.speed);
    $("slider-spd").value = clamp(led[10] || 3, 1, 5);
    $("val-spd").textContent = `${clamp(led[10] || 3, 1, 5)} / 5`;
    $("led-dir").querySelectorAll("button").forEach(b => b.classList.toggle("active", +b.dataset.dir === (led[11] ? 1 : 0)));
    $("chk-rainbow").checked = state.ledLocalRainbow;
    $("led-color").value = rgbToHex(...state.ledLocalColor);
    $("btn-brush").textContent = state.brushOn ? t("brushOn") : t("brushOff");
    $("btn-brush").classList.toggle("btn-primary", state.brushOn);
    $("btn-brush").classList.toggle("dirty", state.brushOn);

    const sw = $("brush-swatches"); sw.innerHTML = "";
    for (const hex of ["#E85A1A","#1A1A18","#F8F7F4","#1E9E5A","#2563EB","#D97706","#9333EA","#0891B2"]) {
      const d = document.createElement("button"); d.className = "swatch"; d.style.background = hex;
      d.onclick = () => { state.brushRgb = hexToRgb(hex); $("brush-color").value = hex; $("brush-hex").value = hex; };
      sw.appendChild(d);
    }
  }

  function renderCalibration() {
    const calCnt = KEYS.filter(k => state.sensors.get(k.id)?.calibrated).length;
    $("cal-summary").textContent = `${calCnt} / 82 ${state.lang==="ru"?"откалибровано":"calibrated"}`;
    const btn = $("btn-cal-toggle");
    btn.textContent = state.streamMode === "calib" ? t("calFinish") : t("calStart");
    btn.classList.toggle("btn-primary", state.streamMode === "calib");
    btn.classList.toggle("dirty", state.streamMode === "calib");
    btn.classList.toggle("btn-solid", state.streamMode !== "calib");
    const id = primaryKeyId();
    const s = state.sensors.get(id);
    $("cal-key-title").textContent = `${KEY_BY_ID.get(id)?.label || "?"} · id ${id}`;
    $("cal-packets").textContent = `${state.calPackets} packets`;
    $("cal-st").textContent = !s ? "—" : s.calibrated ? t("calibrated") : t("uncalibrated");
    $("cal-rest").textContent = s ? s.rest_adc : "—";
    $("cal-bot").textContent = s ? `${s.bottom_adc} (f=${s.bottom_flag?1:0})` : "—";
    $("cal-live").textContent = s ? s.live_adc : "—";
    $("cal-trv").textContent = s ? `${(s.travel/100).toFixed(2)} / ${(s.stroke_dmm/10).toFixed(1)} mm` : "—";
    $("cal-drift").textContent = s ? `${s.rest_adc - s.live_adc >= 0 ? "+" : ""}${s.rest_adc - s.live_adc}` : "—";
  }

  function renderProfiles() {
    const pl = $("prof-list"); pl.innerHTML = state.profiles.length ? "" : `<div class="sub">${state.lang==="ru"?"Нет сохранённых профилей.":"No saved profiles yet."}</div>`;
    for (const p of state.profiles) {
      const r = document.createElement("div"); r.className = "list-item";
      r.innerHTML = `<div><strong>${p.name}</strong><div class="meta">${p.created_at || ""}</div></div>`;
      const act = document.createElement("div"); act.className = "inline-row";
      const ap = document.createElement("button"); ap.className = "btn btn-solid"; ap.textContent = t("apply");
      ap.onclick = () => post({ cmd: "apply_profile", name: p.name });
      const ex = document.createElement("button"); ex.className = "chip"; ex.textContent = "JSON";
      ex.onclick = () => post({ cmd: "export_profile", name: p.name });
      const dl = document.createElement("button"); dl.className = "chip"; dl.textContent = "×";
      dl.onclick = () => post({ cmd: "delete_profile", name: p.name });
      act.append(ap, ex, dl); r.appendChild(act); pl.appendChild(r);
    }

    const bl = $("bkp-list"); bl.innerHTML = state.backups.length ? "" : `<div class="sub">${state.lang==="ru"?"Создаются автоматически при подключении и сбросе.":"Created automatically on connect and resets."}</div>`;
    for (const b of state.backups) {
      const r = document.createElement("div"); r.className = "list-item";
      r.innerHTML = `<div><strong>${b.label}</strong><div class="meta">${b.created_at || ""}</div></div>`;
      const rs = document.createElement("button"); rs.className = "chip"; rs.textContent = t("restore");
      rs.onclick = () => post({ cmd: "restore_backup", path: b.path });
      r.appendChild(rs); bl.appendChild(r);
    }
  }

  function renderSystem() {
    const s = state.dump.settings;
    $("poll-rates").querySelectorAll("button").forEach(b => b.classList.toggle("active", +b.dataset.poll === s[5]));
    $("slider-sleep").value = s[3];
    $("val-sleep").textContent = s[3] === 0 ? "Off" : `${s[3]} min`;
    $("slider-dz-top").value = s[8];
    $("val-dz-top").textContent = `${(s[8]/100).toFixed(2)} mm`;
    $("slider-dz-bot").value = s[9];
    $("val-dz-bot").textContent = `${(s[9]/100).toFixed(2)} mm`;
    $("chk-stab").checked = s[11] === 1;
    $("chk-adap").checked = s[14] === 1;
    $("chk-wake").checked = s[15] === 1;
    $("chk-autobkp").checked = !!state.cfg.auto_backup;
    $("chk-tray").checked = !!state.cfg.close_to_tray;
    $("chk-autostart").checked = !!state.cfg.autostart;
    $("chk-autoupdate").checked = !!state.cfg.check_updates;
    $("app-version").textContent = `v${state.version}`;
    $("btn-toggle-demo").textContent = state.meta?.is_demo ? t("liveMode") : t("demoMode");

    const info = decodeInfo(state.dump.info);
    $("diag-info").textContent = state.meta
      ? `${hex2(state.meta.vid>>8)}${hex2(state.meta.vid&0xFF)}:${hex2(state.meta.pid>>8)}${hex2(state.meta.pid&0xFF)} · ${state.meta.usb_manufacturer}/${state.meta.usb_product} · FW v${info.fw} · macroCap ${info.macroCap}B · 0xFF67=${state.meta.has_bulk_ff67} (tftFrames=${info.tftFrames})`
      : "—";

    const regHost = $("diag-regions"); regHost.innerHTML = "";
    for (const [key, label] of [["info","0x10 info"],["settings","0x11 set"],["keys","0x12 keys"],["led","0x13 led"],["colors","0x14 rgb"],["macros","0x15 mac"],["fn_layer","0x16 fn"],["rt","0x17 rt"],["dks","0x18 dks"],["music","0x32 mus"]]) {
      const b = document.createElement("button");
      b.className = `chip${state.diagRegion === key ? " active" : ""}`;
      b.textContent = label;
      b.onclick = () => { state.diagRegion = key; renderSystem(); };
      regHost.appendChild(b);
    }
    const bytes = state.dump[state.diagRegion] || [];
    let hex = "";
    for (let i = 0; i < Math.min(bytes.length, 512); i += 16) {
      const slice = bytes.slice(i, i + 16);
      const h = slice.map(hex2).join(" ").padEnd(47, " ");
      const a = slice.map(x => x >= 32 && x <= 126 ? String.fromCharCode(x) : ".").join("");
      hex += `${i.toString(16).toUpperCase().padStart(4,"0")}  ${h}  ${a}\n`;
    }
    $("diag-hex").textContent = hex || "(empty)";
    $("raw-log").textContent = state.rawLog.slice(0, 8).join("\n");
  }

  function applyLocalization() {
    document.querySelectorAll("#lang-toggle button").forEach(b => b.classList.toggle("active", b.dataset.lang === state.lang));
    document.querySelectorAll("#nav-tabs .tab").forEach(b => b.textContent = t("tabs")[b.dataset.tab]);
    const textMap = {
      "grp-all":"all","grp-arrows":"arrows","grp-alphas":"alphas","grp-mods":"mods","grp-nav":"nav","grp-clear":"clear",
      "lbl-act-title":"actTitle","lbl-act-point":"actPoint","lbl-rt-on":"rtOn","lbl-rt-link":"rtLink",
      "lbl-rt-press":"rtPress","lbl-rt-rel":"rtRel","lbl-cont":"cont","lbl-bopt":"bopt",
      "lbl-monitor-title":"monTitle","lbl-monitor-sub":"monSub",
      "lbl-km-title":"kmTitle","km-base":"base","km-fn":"fn","btn-km-swap":"swap2","btn-km-reset-key":"resetKey","btn-km-reset-layer":"resetLayer",
      "lbl-adv-title":"advTitle","lbl-adv-list":"advList",
      "lbl-mac-title":"macTitle","lbl-mac-list":"macList","lbl-mac-name":"macName","lbl-mac-add":"macAdd","lbl-mac-mouse":"mouse","lbl-mac-norm":"macNorm","lbl-mac-bind":"macBind","lbl-mac-steps":"macSteps",
      "lbl-led-fx":"ledFx","lbl-led-br":"ledBr","lbl-led-spd":"ledSpd","lbl-led-rb":"ledRb","lbl-perkey":"perKey","lbl-perkey-sub":"perKeySub",
      "lbl-fill":"fill","lbl-grad":"grad","lbl-themes":"themes",
      "lbl-cal-title":"calTitle","lbl-prof-title":"profTitle","lbl-bkp-title":"bkpTitle","btn-prof-save":"saveCur","btn-prof-import":"import","btn-prof-folder":"folder","btn-bkp-refresh":"refresh","btn-bkp-folder":"folder",
      "lbl-hw-title":"hwTitle","lbl-poll":"poll","lbl-sleep":"sleep","lbl-dz-top":"dzTop","lbl-dz-bot":"dzBot","lbl-stab":"stab","lbl-adap":"adap","lbl-wake":"wake","lbl-reset":"resetLbl",
      "lbl-app-title":"appTitle","lbl-autobkp":"autoBkp","lbl-tray":"tray","lbl-autostart":"autostart","lbl-autoupdate":"autoUpd",
      "btn-check-update":"checkUpd","lbl-diag-title":"diagTitle","btn-copy-report":"copyRep","btn-raw-send":"send",
      "empty-title":"connecting","empty-desc":"connHint","btn-retry":"retry","btn-open-demo":"openDemo",
      "led-quirk-note":"ledQuirk","cal-hint":"calHint","btn-cal-clear":"calClear","lg-ok":"lgOk","lg-un":"lgUn","lg-dr":"lgDr",
      "cal-l-st":"calSt","cal-l-rest":"calRest","cal-l-bot":"calBot","cal-l-live":"calLive","cal-l-trv":"calTrv","cal-l-drift":"calDrift",
      "btn-mac-new":"macNew","btn-mac-clear":"macClear","btn-mac-add":"macTap","btn-mac-norm":"apply","btn-mac-bind":"macBindBtn","btn-grad-apply":"apply",
    };
    for (const [id, key] of Object.entries(textMap)) {
      const el = $(id);
      if (el) el.textContent = t(key);
    }
    const kmSearch = $("km-search"); if (kmSearch) kmSearch.placeholder = t("kmFilter");
    const profName = $("prof-name"); if (profName) profName.placeholder = t("profPh");
  }

  function renderAll() {
    applyLocalization();
    $("empty-state").classList.toggle("hidden", state.connected);
    const showBoard = state.connected && ["actuation","keymap","advanced","lighting","calibration"].includes(state.tab);
    $("board-stage").classList.toggle("hidden", !showBoard);
    $("panel-area").classList.toggle("hidden", !state.connected);

    document.querySelectorAll("#nav-tabs .tab").forEach(b => b.classList.toggle("active", b.dataset.tab === state.tab));
    document.querySelectorAll(".tab-pane").forEach(p => p.classList.toggle("active", p.id === `pane-${state.tab}`));

    const led = $("status-led"), stTxt = $("status-text");
    if (state.connected && state.meta) {
      const info = decodeInfo(state.dump.info);
      const poll = state.dump.settings[5] === 6 ? "8 kHz" : state.dump.settings[5] === 5 ? "4 kHz" : "1 kHz";
      led.className = `led ${state.meta.is_demo ? "demo" : "online"}`;
      const vidpid = `${state.meta.vid.toString(16).toUpperCase().padStart(4,"0")}:${state.meta.pid.toString(16).toUpperCase().padStart(4,"0")}`;
      stTxt.textContent = state.meta.is_demo ? `DEMO · ${vidpid}` : `${vidpid} · v${info.fw} · ${poll}`;
    } else {
      led.className = "led";
      stTxt.textContent = state.lang === "ru" ? "Подключение…" : "Connecting…";
    }

    if (!state.connected || !state.dump) return;
    renderBoardVisuals(performance.now() / 1000);
    updateSaveButtons();
    if (state.tab === "actuation") renderActuation();
    else if (state.tab === "keymap") renderKeymap();
    else if (state.tab === "advanced") renderAdvanced();
    else if (state.tab === "macros") renderMacros();
    else if (state.tab === "lighting") renderLighting();
    else if (state.tab === "calibration") renderCalibration();
    else if (state.tab === "profiles") renderProfiles();
    else if (state.tab === "system") renderSystem();
  }

  // ---- Wire DOM controls ----
  function wireControls() {
    document.querySelectorAll("#nav-tabs .tab").forEach(b => b.onclick = () => {
      state.tab = b.dataset.tab;
      if (state.tab === "profiles") post({ cmd: "list_profiles" });
      renderAll();
    });
    document.querySelectorAll("#lang-toggle button").forEach(b => b.onclick = () => {
      state.lang = b.dataset.lang;
      post({ cmd: "save_cfg", patch: { lang: state.lang === "ru" ? "Ru" : "En" } });
      renderAll();
    });
    $("btn-reload").onclick = () => post({ cmd: state.connected ? "read_all" : "connect" });
    $("btn-retry").onclick = () => post({ cmd: "connect" });
    $("btn-open-demo").onclick = () => post({ cmd: "connect_demo" });

    // Group select
    document.querySelectorAll("#group-bar .chip").forEach(b => b.onclick = () => {
      const g = b.dataset.group;
      state.selected.clear();
      if (g !== "clear") for (const id of (GROUPS[g] || [])) state.selected.add(id);
      renderAll();
    });

    // Actuation presets
    document.querySelectorAll("#rt-presets .chip").forEach(b => b.onclick = () => {
      const presets = { fps:[10,8,8,1], cs2:[30,12,12,1], balanced:[120,20,20,1], typing:[180,0,0,0], safe:[240,0,0,0] };
      const [act, press, rel, flags] = presets[b.dataset.preset];
      for (const id of getSelectedIds()) writeRtKey(id, { act, press, rel, flags });
      state.dirty.rt = true; renderAll();
    });

    const updateActSlider = (val) => {
      for (const id of getSelectedIds()) writeRtKey(id, { act: val });
      state.dirty.rt = true; updateSaveButtons(); renderActuation(); renderBoardVisuals();
    };
    const updatePressSlider = (val) => {
      const link = $("chk-rt-link").checked;
      for (const id of getSelectedIds()) writeRtKey(id, link ? { press: val, rel: val } : { press: val });
      state.dirty.rt = true; updateSaveButtons(); renderActuation(); renderBoardVisuals();
    };
    const updateRelSlider = (val) => {
      const link = $("chk-rt-link").checked;
      for (const id of getSelectedIds()) writeRtKey(id, link ? { press: val, rel: val } : { rel: val });
      state.dirty.rt = true; updateSaveButtons(); renderActuation(); renderBoardVisuals();
    };
    $("slider-act").oninput = e => updateActSlider(+e.target.value);
    $("slider-press").oninput = e => updatePressSlider(+e.target.value);
    $("slider-rel").oninput = e => updateRelSlider(+e.target.value);
    document.querySelectorAll(".step-btn").forEach(b => b.onclick = () => {
      const tgt = b.dataset.target, delta = +b.dataset.delta;
      const el = tgt === "act" ? $("slider-act") : tgt === "press" ? $("slider-press") : $("slider-rel");
      const next = clamp(+el.value + delta, +el.min, +el.max);
      if (tgt === "act") updateActSlider(next);
      else if (tgt === "press") updatePressSlider(next);
      else updateRelSlider(next);
    });
    $("chk-rt").onchange = e => {
      const on = e.target.checked;
      const def = state.limits.sens_default;
      for (const id of getSelectedIds()) writeRtKey(id, { press: on ? def : 0, rel: on ? def : 0 });
      state.dirty.rt = true; renderAll();
    };
    const bindFlag = (elId, bit) => $(elId).onchange = e => {
      for (const id of getSelectedIds()) {
        const cur = decodeRt(id);
        writeRtKey(id, { flags: e.target.checked ? (cur.flags | bit) : (cur.flags & ~bit) });
      }
      state.dirty.rt = true; updateSaveButtons();
    };
    bindFlag("chk-cont", 1); bindFlag("chk-bopt", 2); bindFlag("chk-ramp", 4);
    $("num-sw").onchange = e => {
      for (const id of getSelectedIds()) writeRtKey(id, { sw: clamp(+e.target.value, 0, 15) });
      state.dirty.rt = true; updateSaveButtons();
    };
    $("btn-save-rt").onclick = () => post({ cmd: "write_region", kind: "Rt", data: state.dump.rt, commit: true });
    $("btn-stream-toggle").onclick = () => {
      const next = state.streamMode === "sim" ? "off" : "sim";
      post({ cmd: "set_stream", mode: next });
    };

    // Keymap
    $("km-base").onclick = () => { state.kmLayer = "base"; renderAll(); };
    $("km-fn").onclick = () => { state.kmLayer = "fn"; renderAll(); };
    $("km-search").oninput = () => renderKeymap();
    $("btn-km-reset-key").onclick = () => {
      const buf = state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys;
      for (const id of getSelectedIds()) setBinding(buf, id, { type: "default" });
      state.dirty[state.kmLayer === "fn" ? "fn" : "keys"] = true; renderAll();
    };
    $("btn-km-reset-layer").onclick = () => {
      const buf = state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys;
      buf.fill(0);
      state.dirty[state.kmLayer === "fn" ? "fn" : "keys"] = true; renderAll();
    };
    $("btn-km-swap").onclick = () => {
      if (state.selected.size !== 2) return;
      const [a, b] = Array.from(state.selected);
      const buf = state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys;
      const ba = decodeBinding(buf, a), bb = decodeBinding(buf, b);
      const ha = KEY_BY_ID.get(a)?.hid || 0, hb = KEY_BY_ID.get(b)?.hid || 0;
      setBinding(buf, a, bb.type === "default" ? { type: "key", mods: 0, code: hb } : bb);
      setBinding(buf, b, ba.type === "default" ? { type: "key", mods: 0, code: ha } : ba);
      state.dirty[state.kmLayer === "fn" ? "fn" : "keys"] = true; renderAll();
    };
    $("btn-save-km").onclick = () => {
      const isFn = state.kmLayer === "fn";
      post({ cmd: "write_region", kind: isFn ? "FnLayer" : "Keys", data: isFn ? state.dump.fn_layer : state.dump.keys, commit: true });
    };

    // Advanced
    document.querySelectorAll("#adv-modes .chip").forEach(b => b.onclick = () => { state.advMode = b.dataset.adv; renderAdvanced(); });
    $("btn-save-adv").onclick = () => {
      post({ cmd: "write_region", kind: "Dks", data: state.dump.dks, commit: false });
      post({ cmd: "write_region", kind: "Keys", data: state.dump.keys, commit: true });
    };

    // Macros
    $("btn-mac-new").onclick = () => {
      if (state.macros.length >= MACRO_MAX) return;
      state.macros.push([]); state.macroNames.push(`Macro #${state.macros.length}`);
      state.macSel = state.macros.length - 1; state.dirty.macros = true; updateSaveButtons(); renderMacros();
    };
    $("mac-name-input").oninput = e => { state.macroNames[state.macSel] = e.target.value; };
    $("btn-mac-rec").onclick = () => {
      if (!state.macros[state.macSel]) {
        state.macros.push([]); state.macroNames.push("Macro #1"); state.macSel = 0;
      }
      state.macRec = !state.macRec;
      post({ cmd: "macro_record", active: state.macRec });
      renderMacros();
    };
    $("btn-mac-clear").onclick = () => {
      if (state.macros[state.macSel]) { state.macros[state.macSel] = []; state.dirty.macros = true; updateSaveButtons(); renderMacros(); }
    };
    $("mac-add-mouse").onchange = () => renderMacros();
    $("btn-mac-add").onclick = () => {
      const m = state.macros[state.macSel]; if (!m) return;
      const code = +$("mac-add-code").value, mouse = $("mac-add-mouse").checked, delay = clamp(+$("mac-add-delay").value, 0, 5000);
      m.push({ code, down: true, mouse, delay }, { code, down: false, mouse, delay });
      state.dirty.macros = true; updateSaveButtons(); renderMacros();
    };
    $("btn-mac-norm").onclick = () => {
      const m = state.macros[state.macSel]; if (!m) return;
      const ms = clamp(+$("mac-norm-ms").value, 0, 1000);
      m.forEach(e => e.delay = ms); state.dirty.macros = true; updateSaveButtons(); renderMacros();
    };
    $("mac-bind-mode").onchange = () => renderMacros();
    $("btn-mac-bind").onclick = () => {
      if (!state.macros[state.macSel]) return;
      const mode = +$("mac-bind-mode").value, repeat = clamp(+$("mac-bind-rep").value, 1, 255);
      for (const id of getSelectedIds()) setBinding(state.dump.keys, id, { type: "macro", index: state.macSel, mode, repeat });
      state.dirty.keys = true; updateSaveButtons(); showToast("Macro bound — save Keymap or Macros");
    };
    $("btn-save-mac").onclick = () => {
      const encoded = encodeMacrosToDump(state.macros);
      state.dump.macros = encoded;
      post({ cmd: "save_macro_names", names: state.macroNames });
      post({ cmd: "write_region", kind: "Macros", data: encoded, commit: !state.dirty.keys });
      if (state.dirty.keys) post({ cmd: "write_region", kind: "Keys", data: state.dump.keys, commit: true });
    };

    // Lighting
    $("slider-br").oninput = e => { state.dump.led[9] = +e.target.value; $("val-br").textContent = `${e.target.value} / 5`; state.dirty.led = true; updateSaveButtons(); };
    $("slider-spd").oninput = e => { state.dump.led[10] = +e.target.value; $("val-spd").textContent = `${e.target.value} / 5`; state.dirty.led = true; updateSaveButtons(); };
    $("led-dir").querySelectorAll("button").forEach(b => b.onclick = () => { state.dump.led[11] = +b.dataset.dir; state.dirty.led = true; renderLighting(); updateSaveButtons(); });
    $("chk-rainbow").onchange = e => { state.ledLocalRainbow = e.target.checked; state.dump.led[8] = e.target.checked ? 1 : 0; state.dirty.led = true; updateSaveButtons(); };
    $("led-color").oninput = e => {
      const rgb = hexToRgb(e.target.value); if (!rgb) return;
      state.ledLocalColor = rgb;
      state.dump.led[1] = rgb[0]; state.dump.led[2] = rgb[1]; state.dump.led[3] = rgb[2];
      state.dirty.led = true; updateSaveButtons();
    };
    $("btn-brush").onclick = () => {
      state.brushOn = !state.brushOn;
      if (state.brushOn && state.dump.led[0] !== CUSTOM_FX) { state.dump.led[0] = CUSTOM_FX; state.dirty.led = true; }
      renderLighting(); updateSaveButtons();
    };
    $("brush-color").oninput = e => { const rgb = hexToRgb(e.target.value); if (rgb) { state.brushRgb = rgb; $("brush-hex").value = e.target.value.toUpperCase(); } };
    $("brush-hex").oninput = e => { const rgb = hexToRgb(e.target.value); if (rgb) { state.brushRgb = rgb; $("brush-color").value = rgbToHex(...rgb); } };
    document.querySelectorAll("[data-fill]").forEach(b => b.onclick = () => {
      const g = b.dataset.fill;
      const ids = g === "clear" ? ALL_IDS : (GROUPS[g] || ALL_IDS);
      const col = g === "clear" ? [0,0,0] : state.brushRgb;
      state.dump.led[0] = CUSTOM_FX; state.dirty.led = true; state.dirty.colors = true;
      for (const id of ids) { if (id < 126) { const o = id*4; state.dump.colors[o]=id; state.dump.colors[o+1]=col[0]; state.dump.colors[o+2]=col[1]; state.dump.colors[o+3]=col[2]; } }
      updateSaveButtons(); renderLighting();
    });
    $("btn-grad-apply").onclick = () => {
      const a = hexToRgb($("grad-a").value) || [232,90,26], b = hexToRgb($("grad-b").value) || [26,26,24];
      state.dump.led[0] = CUSTOM_FX; state.dirty.led = true; state.dirty.colors = true;
      for (const k of KEYS) {
        if (k.id >= 126) continue;
        const t = clamp(k.x / BOARD_W, 0, 1);
        const o = k.id * 4;
        state.dump.colors[o] = k.id;
        state.dump.colors[o+1] = Math.round(a[0] + (b[0]-a[0])*t);
        state.dump.colors[o+2] = Math.round(a[1] + (b[1]-a[1])*t);
        state.dump.colors[o+3] = Math.round(a[2] + (b[2]-a[2])*t);
      }
      updateSaveButtons(); renderLighting();
    };
    document.querySelectorAll("#rgb-presets [data-theme]").forEach(b => b.onclick = () => {
      const name = b.dataset.theme;
      state.dump.led[0] = CUSTOM_FX; state.dirty.led = true; state.dirty.colors = true;
      for (const k of KEYS) {
        if (k.id >= 126) continue;
        let rgb = [60,60,58];
        if (name === "braun") rgb = GROUPS.wasd.includes(k.id) ? [232,90,26] : (k.isMod ? [72,70,66] : [235,232,224]);
        else if (name === "warm") { const t = k.y / BOARD_H; rgb = [245, Math.round(170*(1-t)+70*t), Math.round(45*(1-t)+15*t)]; }
        else if (name === "ice") rgb = (GROUPS.wasd.includes(k.id)||GROUPS.arrows.includes(k.id)) ? [255,255,255] : [65,145,230];
        else if (name === "focus") rgb = GROUPS.wasd.includes(k.id) ? [232,90,26] : ([17,18,19,20,35,36,52,64,80,83].includes(k.id) ? [220,175,40] : [28,28,32]);
        else rgb = GROUPS.wasd.includes(k.id) ? [37,99,235] : (GROUPS.arrows.includes(k.id) ? [232,90,26] : [50,65,98]);
        const o = k.id*4; state.dump.colors[o]=k.id; state.dump.colors[o+1]=rgb[0]; state.dump.colors[o+2]=rgb[1]; state.dump.colors[o+3]=rgb[2];
      }
      updateSaveButtons(); renderLighting();
    });
    $("btn-save-led").onclick = () => {
      // Ensure standard framing bytes on LED packet
      state.dump.led[4] = 0xFF; state.dump.led[14] = 0xAA; state.dump.led[15] = 0x55;
      if (state.dirty.colors) post({ cmd: "write_region", kind: "Colors", data: state.dump.colors, commit: false });
      post({ cmd: "write_region", kind: "Led", data: state.dump.led, commit: true });
    };

    // Calibration
    $("btn-cal-toggle").onclick = () => {
      const next = state.streamMode === "calib" ? "off" : "calib";
      if (next === "calib") { state.sensors.clear(); state.calPackets = 0; }
      post({ cmd: "set_stream", mode: next });
    };
    $("btn-cal-clear").onclick = () => $("cal-confirm").classList.remove("hidden");
    $("btn-cal-confirm-no").onclick = () => $("cal-confirm").classList.add("hidden");
    $("btn-cal-confirm-yes").onclick = () => { $("cal-confirm").classList.add("hidden"); post({ cmd: "reset", arg: 5 }); };

    // Profiles
    $("btn-prof-save").onclick = () => {
      const name = $("prof-name").value.trim(); if (!name) return;
      post({ cmd: "save_profile", name, dump: state.dump, macroNames: state.macroNames });
      $("prof-name").value = "";
    };
    $("btn-prof-import").onclick = () => post({ cmd: "import_profile" });
    $("btn-prof-folder").onclick = () => post({ cmd: "open_folder", which: "profiles" });
    $("btn-bkp-refresh").onclick = () => post({ cmd: "list_profiles" });
    $("btn-bkp-folder").onclick = () => post({ cmd: "open_folder", which: "backups" });

    // System settings
    $("poll-rates").querySelectorAll("button").forEach(b => b.onclick = () => { state.dump.settings[5] = +b.dataset.poll; state.dirty.settings = true; renderSystem(); updateSaveButtons(); });
    $("slider-sleep").oninput = e => { state.dump.settings[3] = +e.target.value; $("val-sleep").textContent = e.target.value == 0 ? "Off" : `${e.target.value} min`; state.dirty.settings = true; updateSaveButtons(); };
    $("slider-dz-top").oninput = e => { state.dump.settings[8] = +e.target.value; $("val-dz-top").textContent = `${(+e.target.value/100).toFixed(2)} mm`; state.dirty.settings = true; updateSaveButtons(); };
    $("slider-dz-bot").oninput = e => { state.dump.settings[9] = +e.target.value; $("val-dz-bot").textContent = `${(+e.target.value/100).toFixed(2)} mm`; state.dirty.settings = true; updateSaveButtons(); };
    $("chk-stab").onchange = e => { state.dump.settings[11] = e.target.checked ? 1 : 0; state.dirty.settings = true; updateSaveButtons(); };
    $("chk-adap").onchange = e => { state.dump.settings[14] = e.target.checked ? 1 : 0; state.dirty.settings = true; updateSaveButtons(); };
    $("chk-wake").onchange = e => { state.dump.settings[15] = e.target.checked ? 1 : 0; state.dirty.settings = true; updateSaveButtons(); };
    $("btn-save-settings").onclick = () => post({ cmd: "write_region", kind: "Settings", data: state.dump.settings, commit: true });

    document.querySelectorAll("[data-reset]").forEach(b => b.onclick = () => {
      state.pendingReset = +b.dataset.reset;
      $("reset-confirm-text").textContent = `Auto-backup & reset (${b.textContent})?`;
      $("reset-confirm").classList.remove("hidden");
    });
    $("btn-reset-no").onclick = () => $("reset-confirm").classList.add("hidden");
    $("btn-reset-yes").onclick = () => { $("reset-confirm").classList.add("hidden"); post({ cmd: "reset", arg: state.pendingReset }); };

    $("chk-autobkp").onchange = e => { state.cfg.auto_backup = e.target.checked; post({ cmd: "save_cfg", patch: { auto_backup: e.target.checked } }); };
    $("chk-tray").onchange = e => { state.cfg.close_to_tray = e.target.checked; post({ cmd: "save_cfg", patch: { close_to_tray: e.target.checked } }); };
    $("chk-autostart").onchange = e => { state.cfg.autostart = e.target.checked; post({ cmd: "set_autostart", enabled: e.target.checked }); };
    $("chk-autoupdate").onchange = e => { state.cfg.check_updates = e.target.checked; post({ cmd: "save_cfg", patch: { check_updates: e.target.checked } }); };
    $("btn-check-update").onclick = () => post({ cmd: "check_updates" });
    $("btn-top-update").onclick = () => { if (state.updateInfo) post({ cmd: "install_update", info: state.updateInfo }); };
    $("btn-toggle-demo").onclick = () => post({ cmd: state.meta?.is_demo ? "connect" : "connect_demo" });

    $("btn-raw-send").onclick = () => {
      const toks = $("raw-input").value.trim().split(/\s+/).slice(0, 64).map(x => parseInt(x.replace(/^0x/i,""), 16) || 0);
      while (toks.length < 64) toks.push(0);
      toks[0] = 0xAA;
      state.rawLog.unshift(`TX  ${toks.slice(0, 16).map(hex2).join(" ")}`);
      renderSystem();
      post({ cmd: "send_raw", packet: toks });
    };
    $("btn-copy-report").onclick = () => {
      const info = decodeInfo(state.dump.info);
      const rep = `### AK820 Control Support Report\n- Device: ${state.meta?.model_name} (${state.meta?.vid.toString(16)}:${state.meta?.pid.toString(16)})\n- Firmware: v${info.fw}\n- Info: \`${state.dump.info.slice(0,24).map(hex2).join(" ")}\`\n`;
      navigator.clipboard?.writeText(rep);
      showToast("Support report copied");
    };
  }

  // ---- Incoming events from Rust backend ----
  window.__ak820 = function (evt) {
    switch (evt.type) {
      case "init":
        state.lang = evt.lang || "en";
        state.cfg = evt.cfg || state.cfg;
        state.version = evt.version || state.version;
        state.macroNames = evt.macroNames || [];
        state.profiles = evt.profiles || [];
        state.backups = evt.backups || [];
        if (evt.tab) state.tab = evt.tab;
        renderAll();
        break;
      case "connected":
        state.connected = true;
        state.meta = evt.meta;
        state.dump = evt.dump;
        state.limits = evt.limits || state.limits;
        state.macros = decodeMacrosFromDump(evt.dump.macros);
        if (!evt.meta.is_demo) {
          // Initialize local color from saved preference or default warm orange if v1.06 returned white quirk
          const led = evt.dump.led;
          if (!(led[1] === 255 && led[2] === 255 && led[3] === 255 && led[8] === 1)) {
            state.ledLocalColor = [led[1], led[2], led[3]];
            state.ledLocalRainbow = led[8] === 1;
          }
        }
        state.dirty = { rt:false, keys:false, fn:false, dks:false, macros:false, led:false, colors:false, settings:false };
        renderAll();
        break;
      case "disconnected":
        state.connected = false;
        state.meta = null;
        state.streamMode = "off";
        if (evt.reason) $("empty-desc").textContent = evt.reason;
        renderAll();
        break;
      case "write_done": {
        const map = { Rt:"rt", Keys:"keys", FnLayer:"fn", Dks:"dks", Macros:"macros", Led:"led", Colors:"colors", Settings:"settings" };
        if (evt.ok && map[evt.kind]) state.dirty[map[evt.kind]] = false;
        updateSaveButtons();
        showToast(evt.message, !evt.ok);
        break;
      }
      case "stream_changed":
        state.streamMode = evt.mode;
        renderAll();
        break;
      case "sensors": {
        state.calPackets += evt.batch.length;
        for (const s of evt.batch) {
          state.sensors.set(s.key_id, s);
          if (state.streamMode === "sim") {
            state.liveKeyId = s.key_id;
            state.spark.push(s.travel / 100);
            if (state.spark.length > 70) state.spark.shift();
          }
        }
        if (state.tab === "actuation") { renderSwitchMonitor(); renderBoardVisuals(); }
        else if (state.tab === "calibration") { renderCalibration(); renderBoardVisuals(); }
        break;
      }
      case "macro_evt": {
        const m = state.macros[state.macSel];
        if (m) {
          if (m.length && evt.delay > 0) m[m.length - 1].delay = evt.delay;
          m.push({ code: evt.code, down: evt.down, mouse: evt.mouse, delay: 0 });
          state.dirty.macros = true;
          updateSaveButtons(); renderMacros();
        }
        break;
      }
      case "profiles":
        state.profiles = evt.profiles || [];
        state.backups = evt.backups || [];
        if (state.tab === "profiles") renderProfiles();
        break;
      case "raw_result":
        state.rawLog.unshift(`${evt.ok ? "RX" : "ERR"} ${evt.summary}  ${evt.hex.slice(0, 47)}`);
        if (state.tab === "system") renderSystem();
        break;
      case "update": {
        const bar = $("update-bar"), msg = $("update-msg"), pill = $("btn-top-update");
        if (evt.state === "checking") msg.textContent = "Checking…";
        else if (evt.state === "up_to_date") { msg.textContent = "Up to date"; pill.classList.add("hidden"); bar.classList.add("hidden"); }
        else if (evt.state === "available") {
          state.updateInfo = evt.info;
          msg.textContent = `v${evt.info.version} available`;
          pill.textContent = `Update v${evt.info.version}`;
          pill.classList.remove("hidden");
        } else if (evt.state === "progress") {
          bar.classList.remove("hidden");
          const pct = evt.total ? Math.round((evt.downloaded / evt.total) * 100) : 0;
          $("update-bar-fill").style.width = `${pct}%`;
          msg.textContent = `${pct}%`;
        } else if (evt.state === "error") {
          msg.textContent = evt.message;
          showToast(evt.message, true);
        }
        break;
      }
      case "toast":
        showToast(evt.text, !!evt.err);
        break;
    }
  };

  // Continuous smooth animation loop when on Lighting tab
  function animLoop(now) {
    if (state.connected && state.tab === "lighting") {
      renderBoardVisuals(now / 1000);
    }
    requestAnimationFrame(animLoop);
  }

  buildKeyboard();
  wireControls();
  applyLocalization();
  requestAnimationFrame(animLoop);

  // Standalone browser preview fallback (`?demo=1`) for pixel-accurate headless screenshots
  if (!state.hasIpc) {
    const qp = new URLSearchParams(location.search);
    const demoDump = {
      info: [0,0,0,0x92,0x45,0x0C,0xB1,0x80,0x06,0x01,0,0,0x66,1,8,10,0x20,0x10,0,0,5,0,0,0,0,0,0,0,0,0,0,0],
      settings: [0,0,0,5,0,6,0,0,30,30,0,1,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
      keys: new Array(512).fill(0),
      led: [0x0B,232,90,26,0xFF,0,0,0,1,5,3,0,0,0,0xAA,0x55],
      colors: new Array(512).fill(0),
      macros: new Array(4008).fill(0),
      fn_layer: new Array(512).fill(0),
      rt: new Array(1024).fill(0),
      dks: new Array(1024).fill(0),
      music: new Array(512).fill(0),
    };
    for (const k of KEYS) {
      const o = k.id * 8;
      demoDump.rt[o] = 3; demoDump.rt[o+1] = 1;
      const act = GROUPS.wasd.includes(k.id) ? 10 : 120;
      const rt = GROUPS.wasd.includes(k.id) ? 8 : 16;
      setU16(demoDump.rt, o+2, act); setU16(demoDump.rt, o+4, rt); setU16(demoDump.rt, o+6, rt);
    }
    // Sample SOCD A/D + DKS Shift + Macro #1 (Ctrl+C)
    setBinding(demoDump.keys, 49, { type:"socd", mode:3, key1:4, key2:7 });
    setBinding(demoDump.keys, 51, { type:"socd", mode:3, key1:4, key2:7 });
    setBinding(demoDump.keys, 64, { type:"dks", slot:1 });
    demoDump.macros = encodeMacrosToDump([[
      { code: 0xE0, down: true, mouse: false, delay: 12 },
      { code: 0x06, down: true, mouse: false, delay: 20 },
      { code: 0x06, down: false, mouse: false, delay: 14 },
      { code: 0xE0, down: false, mouse: false, delay: 0 },
    ]]);
    state.ledLocalRainbow = true;
    const reqTab = qp.get("tab") || "actuation";
    window.__ak820({ type:"init", lang: qp.get("lang") || "ru", tab: reqTab, version:"0.4.0", macroNames:["Copy (Ctrl+C)"], profiles:[{name:"CS2 Competitive",created_at:"2026-12-27 22:00"}], backups:[{label:"initial_connect",created_at:"2026-12-27 21:55"}] });
    window.__ak820({ type:"connected", meta:{ model_name:"AJAZZ AK820 MAX HE", vid:0x0C45, pid:0x80B1, usb_manufacturer:"KEYBOARD", usb_product:"AK820MAX", has_bulk_ff67:true, is_demo:false }, dump:demoDump });
    // Populate realistic live travel preview on actuation & calibration tabs
    if (qp.get("stream") === "1" || reqTab === "actuation" || reqTab === "calibration") {
      state.streamMode = reqTab === "calibration" ? "calib" : "sim";
      state.spark = Array.from({length:70},(_,i)=>Math.max(0, Math.sin(i*0.18)*1.7 + Math.sin(i*0.07)*0.5));
      const batch = KEYS.map(k => ({ key_id:k.id, calibrated: k.id !== 106, rest_adc:2510, bottom_adc:1380, bottom_flag:true, live_adc: k.id===34?1860:(k.id===49?2190:2510), travel: k.id===34?184:(k.id===49?95:0), stroke_dmm:34 }));
      window.__ak820({ type:"sensors", batch });
      state.liveKeyId = 34;
      renderAll();
    }
  } else {
    post({ cmd: "ready" });
  }
})();
