/* AK820 Control v0.5.0 — Simple, reliable frontend wired to native Rust HID backend via wry IPC */
(() => {
  "use strict";

  const BOARD_W = 15.5;
  const BOARD_H = 6.25;
  const CUSTOM_FX = 0x80;
  const MAX_ADV = 40;
  const MACRO_MAX = 100;
  const MACRO_REGION = 4008;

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
    [0x12,"Rain","Дождь",1,1,1],[0x09,"Fountain","Фонтан",1,1,0],[0x11,"Ridges","Хребты",1,1,0],
    [0x13,"Pendulum","Маятник",1,1,0],[0x04,"Starry","Звёзды",1,1,0],[0x05,"Snowfall","Снег",1,1,0],
    [0x02,"React on","Реакт +",1,1,0],[0x03,"React off","Реакт −",1,1,0],[0x0D,"Burst","Вспышка",1,1,0],
    [0x0E,"Cross","Крест",1,1,0],[0x0F,"Ripple","Рябь",1,1,0],[0x80,"Per-key","Свой цвет",0,0,0],
  ].map(([id,en,ru,c,s,d]) => ({ id, en, ru, color: !!c, speed: !!s, dir: !!d }));

  // Channel permutations for RGB hardware compatibility (e.g. GRB boards)
  const CHANNEL_MAP = {
    rgb: [0, 1, 2],
    grb: [1, 0, 2],
    bgr: [2, 1, 0],
    rbg: [0, 2, 1],
    gbr: [1, 2, 0],
    brg: [2, 0, 1],
  };
  function toWire(rgb, order) {
    const p = CHANNEL_MAP[order] || [0, 1, 2];
    return [rgb[p[0]], rgb[p[1]], rgb[p[2]]];
  }
  function fromWire(wire, order) {
    const p = CHANNEL_MAP[order] || [0, 1, 2];
    const out = [0, 0, 0];
    out[p[0]] = wire[0];
    out[p[1]] = wire[1];
    out[p[2]] = wire[2];
    return out;
  }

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
      tabs: { actuation:"Actuation", lighting:"Lighting", keymap:"Keymap", macros:"Macros", advanced:"Advanced", calibration:"Calibration", profiles:"Profiles", system:"Settings" },
      reload:"Reload", all:"All", arrows:"Arrows", alphas:"Letters", mods:"Mods", nav:"Nav", clear:"Deselect",
      save:"Save", saved:"Saved", apply:"Apply", remove:"Remove", yes:"Yes", cancel:"Cancel",
      actTitle:"Actuation & Rapid Trigger", actPoint:"Actuation point", rtOn:"Rapid Trigger", rtLink:"Same ↓/↑",
      rtPress:"Press reset (↓)", rtRel:"Release reset (↑)", cont:"Continuous RT", bopt:"Bottom damp",
      monTitle:"Live key travel", monSub:"Press any key on the keyboard — it shows up here automatically.",
      pause:"Pause", resume:"Resume", idle:"Press a key…", unit:"mm",
      ledFx:"Lighting mode", ledBr:"Brightness", ledSpd:"Speed", ledRb:"Rainbow", fxCol:"Color:",
      perKey:"Paint keys", perKeySub:"Click or drag on keys above, then press Save.",
      fill:"Fill:", fillOff:"Turn all off", grad:"Gradient:", order:"Channel order:", rgbTest:"Test R / G / B",
      rgbHelp:"If colors look wrong on the keyboard, press Test R / G / B: F1–F4 should be red, F5–F8 green, F9–F12 blue. If swapped, pick the matching channel order.",
      kmTitle:"Keymap", base:"Base layer", fn:"Fn layer", swap2:"Swap 2", resetKey:"Reset key", resetLayer:"Reset layer",
      kmFilter:"Search key…", fnWarn:"Note: some firmware builds ignore Fn-layer overrides.", defLbl:"default",
      macTitle:"Macros", macList:"List", macNew:"+ New", macName:"Name", rec:"Record", stopRec:"Stop", macClear:"Clear",
      macAdd:"Add press", mouse:"Mouse", macAddBtn:"Add", macNorm:"Same delay (ms)", macBind:"Bind to selected key",
      macBindBtn:"Bind", macSteps:"Steps", m0:"Once", m1:"Repeat N", m2:"Toggle",
      advTitle:"Advanced keys", advList:"Active bindings", addPair:"Add pair", addDks:"Add DKS", addMt:"Add Mod-Tap", addTgl:"Add Toggle",
      calTitle:"Calibration", calStart:"Start calibration", calFinish:"Done & save", calClear:"Reset",
      calHint:"Typing pauses during calibration. Press every yellow key fully down until it turns green, then press Done.",
      calOk:"Calibrated", calUn:"Not calibrated", calDr:"Drift", calSt:"Status", calTrv:"Travel", calRest:"Rest ADC", calBot:"Bottom ADC", calLive:"Live ADC", calDrift:"Drift",
      profTitle:"Profiles", bkpTitle:"Backups", saveCur:"Save", imp:"Import", folder:"Folder", refresh:"Refresh", restore:"Restore", profPh:"Name (e.g. CS2)",
      hwTitle:"Keyboard settings", poll:"Polling rate", sleep:"Sleep (minutes)", dzTop:"Top dead zone", dzBot:"Bottom dead zone",
      stab:"Stability mode", adap:"Adaptive calibration", wake:"Wake on any key", resetLbl:"Reset memory",
      rstKeys:"Keys & RT", rstRgb:"Lighting", rstMac:"Macros", rstCal:"Calibration", rstAll:"Factory reset",
      appTitle:"Application", autoBkp:"Auto-backup before reset", tray:"Minimize to tray on close", autostart:"Start with Windows", autoUpd:"Check GitHub updates",
      checkUpd:"Check updates", demoMode:"Demo mode", liveMode:"Use USB keyboard", diagTitle:"Diagnostics (HID)", copyRep:"Copy report", send:"Send",
      emptyTitle:"Keyboard not connected", emptyDesc:"Connect AK820 MAX HE via USB cable.", retry:"Retry", openDemo:"Open demo",
    },
    ru: {
      tabs: { actuation:"Срабатывание", lighting:"Подсветка", keymap:"Клавиши", macros:"Макросы", advanced:"Функции", calibration:"Калибровка", profiles:"Профили", system:"Настройки" },
      reload:"Обновить", all:"Все", arrows:"Стрелки", alphas:"Буквы", mods:"Модиф.", nav:"Навиг.", clear:"Снять",
      save:"Сохранить", saved:"Сохранено", apply:"Применить", remove:"Удалить", yes:"Да", cancel:"Отмена",
      actTitle:"Срабатывание и Rapid Trigger", actPoint:"Точка срабатывания", rtOn:"Rapid Trigger", rtLink:"Одинаково ↓/↑",
      rtPress:"Чувствительность нажатия (↓)", rtRel:"Чувствительность отпускания (↑)", cont:"Непрерывный RT", bopt:"Сглаживание дна",
      monTitle:"Живой ход клавиши", monSub:"Нажмите любую клавишу на клавиатуре — покажется здесь.",
      pause:"Пауза", resume:"Включить", idle:"Нажмите клавишу…", unit:"мм",
      ledFx:"Режим подсветки", ledBr:"Яркость", ledSpd:"Скорость", ledRb:"Радуга", fxCol:"Цвет:",
      perKey:"Покраска клавиш", perKeySub:"Кликайте или ведите мышкой по клавишам выше, потом нажмите «Сохранить».",
      fill:"Залить:", fillOff:"Выключить все", grad:"Градиент:", order:"Порядок каналов:", rgbTest:"Тест R / G / B",
      rgbHelp:"Если цвета на клавиатуре не совпадают с экраном, нажмите «Тест R / G / B»: F1–F4 должны быть красными, F5–F8 зелёными, F9–F12 синими. Если перепутаны — выберите другой порядок каналов.",
      kmTitle:"Назначение клавиш", base:"Основной слой", fn:"Fn-слой", swap2:"Поменять 2", resetKey:"Сбросить клавишу", resetLayer:"Сбросить слой",
      kmFilter:"Поиск клавиши…", fnWarn:"Примечание: некоторые прошивки игнорируют изменения Fn-слоя.", defLbl:"по умолчанию",
      macTitle:"Макросы", macList:"Список", macNew:"+ Создать", macName:"Название", rec:"Записать", stopRec:"Стоп", macClear:"Очистить",
      macAdd:"Добавить нажатие", mouse:"Мышь", macAddBtn:"Добавить", macNorm:"Одинаковая пауза (мс)", macBind:"Назначить на выбранную клавишу",
      macBindBtn:"Привязать", macSteps:"Шаги", m0:"1 раз", m1:"Повтор N", m2:"Переключатель",
      advTitle:"Расширенные функции", advList:"Активные привязки", addPair:"Добавить пару", addDks:"Добавить DKS", addMt:"Добавить Mod-Tap", addTgl:"Добавить Toggle",
      calTitle:"Калибровка датчиков", calStart:"Начать калибровку", calFinish:"Готово", calClear:"Сброс",
      calHint:"Во время калибровки печать отключается. Нажмите каждую жёлтую клавишу до самого упора, чтобы она стала зелёной, потом нажмите «Готово».",
      calOk:"Откалибрована", calUn:"Не откалибрована", calDr:"Дрейф", calSt:"Статус", calTrv:"Ход", calRest:"Покой ADC", calBot:"Дно ADC", calLive:"Текущий ADC", calDrift:"Дрейф",
      profTitle:"Профили", bkpTitle:"Резервные копии", saveCur:"Сохранить", imp:"Импорт", folder:"Папка", refresh:"Обновить", restore:"Восстановить", profPh:"Название (например, CS2)",
      hwTitle:"Параметры клавиатуры", poll:"Частота опроса", sleep:"Сон (минут)", dzTop:"Верхняя мёртвая зона", dzBot:"Нижняя мёртвая зона",
      stab:"Режим стабильности", adap:"Адаптивная калибровка", wake:"Пробуждение любой клавишей", resetLbl:"Сброс памяти",
      rstKeys:"Клавиши и RT", rstRgb:"Подсветка", rstMac:"Макросы", rstCal:"Калибровка", rstAll:"Полный сброс",
      appTitle:"Приложение", autoBkp:"Автобэкап перед сбросом", tray:"Сворачивать в трей при закрытии", autostart:"Запускать с Windows", autoUpd:"Проверять обновления с GitHub",
      checkUpd:"Проверить обновления", demoMode:"Демо-режим", liveMode:"Реальная USB", diagTitle:"Диагностика (HID)", copyRep:"Копировать отчёт", send:"Отправить",
      emptyTitle:"Клавиатура не подключена", emptyDesc:"Подключите AK820 MAX HE кабелем USB.", retry:"Повторить", openDemo:"Открыть демо",
    },
  };

  // True #000000 OFF swatch first so users never accidentally paint dim #1A1A18 gray!
  const SWATCHES = ["#000000","#FFFFFF","#FF0000","#FF6A00","#FFD600","#00CC44","#00BFFF","#2563EB","#9333EA","#FF2A85"];

  const state = {
    lang: "ru",
    tab: "actuation",
    connected: false,
    meta: null,
    dump: null,
    limits: { travel: 340, actuation_min: 10, actuation_max: 340, actuation_default: 120, sens_min: 8, sens_max: 340, sens_default: 16, zero_actuation: 150 },
    selected: new Set([34]),
    sensors: new Map(),
    liveKeyId: 34,
    streamMode: "off", // off | sim | calib
    simPausedByUser: false,
    resumeSimTimer: null,
    calPackets: 0,
    calDirtyPaint: false,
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
    brushRgb: [37, 99, 235],
    ledLocalColor: [255, 0, 0],
    ledLocalRainbow: false,
    colorOrder: "rgb",
    diagRegion: "info",
    dirty: { rt: false, keys: false, fn: false, dks: false, macros: false, led: false, colors: false, settings: false },
    profiles: [],
    backups: [],
    cfg: { auto_backup: true, close_to_tray: false, check_updates: true, autostart: false, color_order: "rgb" },
    version: "0.5.0",
    pendingReset: null,
    updateInfo: null,
    rawLog: [],
    hasIpc: !!(window.ipc && typeof window.ipc.postMessage === "function"),
  };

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

  function post(msg) {
    if (state.hasIpc) window.ipc.postMessage(JSON.stringify(msg));
  }

  let toastTimer = null;
  function showToast(text, isErr = false) {
    const el = $("toast");
    el.textContent = text;
    el.className = `toast ${isErr ? "err" : ""}`;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => el.classList.add("hidden"), 2800);
  }

  // Real travel in mm: guards against firmware step-tracker overflow (> stroke_mm) using raw ADC.
  function displayTravelMm(s) {
    if (!s) return 0;
    const maxMm = (s.stroke_dmm || 34) / 10;
    if (s.travel / 100 > maxMm + 0.05 && s.rest_adc > s.bottom_adc + 200) {
      return clamp((s.rest_adc - s.live_adc) / (s.rest_adc - s.bottom_adc), 0, 1) * maxMm;
    }
    return clamp(s.travel / 100, 0, maxMm);
  }

  function decodeInfo(buf) {
    if (!buf || buf.length < 22) return { fw: "—", macroCap: 4008, tftFrames: 0 };
    const b8 = buf[8], b9 = buf[9];
    const n = (b8 & 0x0F) + 10 * (b8 >> 4) + 100 * b9;
    return {
      fw: `${Math.floor(n / 100)}.${String(n % 100).padStart(2, "0")}`,
      macroCap: buf[2] + ((buf[3] & 0x7F) << 8),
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
    if (b.type === "mt") return "MT";
    if (b.type === "tgl") return "TGL";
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
    return state.selected.size ? state.selected.values().next().value : 34;
  }

  function ensureStreamForTab() {
    if (!state.connected) return;
    if (state.tab === "actuation") {
      if (!state.simPausedByUser && state.streamMode !== "sim") {
        post({ cmd: "set_stream", mode: "sim" });
      }
    } else if (state.streamMode === "sim") {
      post({ cmd: "set_stream", mode: "off" });
    }
  }

  // ---- Build flat 2D keyboard ----
  const keyEls = new Map();
  function buildKeyboard() {
    const plate = $("keyboard-plate");
    plate.innerHTML = "";
    for (const k of KEYS) {
      const el = document.createElement("div");
      el.className = `key${k.isMod ? " mod" : ""}${k.label.length >= 4 ? " long" : ""}`;
      el.dataset.id = k.id;
      el.style.left = `${(k.x / BOARD_W) * 100}%`;
      el.style.top = `${(k.y / BOARD_H) * 100}%`;
      el.style.width = `${(k.w / BOARD_W) * 100}%`;
      el.style.height = `${(1 / BOARD_H) * 100}%`;

      const inner = document.createElement("div");
      inner.className = "key-inner";
      const lbl = document.createElement("span");
      lbl.className = "key-lbl";
      lbl.textContent = k.label;
      const sub = document.createElement("span");
      sub.className = "key-sub";
      const bar = document.createElement("div");
      bar.className = "key-bar hidden";
      inner.append(lbl, sub, bar);
      el.appendChild(inner);
      plate.appendChild(el);
      keyEls.set(k.id, { el, inner, lbl, sub, bar, key: k });
    }

    let dragStart = null;
    let didDrag = false;
    let painting = false;
    const frame = $("keyboard-chassis");
    const lasso = $("lasso");

    plate.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      const cap = e.target.closest(".key");
      // On Lighting tab, clicking or dragging directly paints keys (switches to custom mode automatically).
      if (state.tab === "lighting") {
        painting = true;
        if (cap) paintKey(+cap.dataset.id);
        return;
      }
      const r = frame.getBoundingClientRect();
      dragStart = { x: e.clientX - r.left, y: e.clientY - r.top, capId: cap ? +cap.dataset.id : null };
      didDrag = false;
    });

    window.addEventListener("pointermove", (e) => {
      if (painting) {
        const cap = document.elementFromPoint(e.clientX, e.clientY)?.closest(".key");
        if (cap) paintKey(+cap.dataset.id);
        return;
      }
      if (!dragStart) return;
      const r = frame.getBoundingClientRect();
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
          if (state.streamMode !== "sim") state.liveKeyId = id;
        }
      }
      dragStart = null;
      didDrag = false;
      renderAll();
    });
  }

  function setPerKeyRgb(id, rgb) {
    if (!state.dump || id >= 126) return;
    const o = id * 4;
    state.dump.colors[o] = id;
    state.dump.colors[o + 1] = rgb[0];
    state.dump.colors[o + 2] = rgb[1];
    state.dump.colors[o + 3] = rgb[2];
  }

  function getPerKeyRgb(id) {
    const o = id * 4;
    return [state.dump.colors[o + 1] || 0, state.dump.colors[o + 2] || 0, state.dump.colors[o + 3] || 0];
  }

  function paintKey(id) {
    if (!state.dump || id >= 126) return;
    if (state.dump.led[0] !== CUSTOM_FX && state.dump.led[0] !== 0x14) {
      state.dump.led[0] = CUSTOM_FX;
      state.dirty.led = true;
    }
    setPerKeyRgb(id, state.brushRgb);
    state.dirty.colors = true;
    updateSaveButtons();
    renderLighting();
    renderBoardVisuals();
  }

  function hsvRgb(h, s, v) {
    h = ((h % 1) + 1) % 1 * 6;
    const i = Math.floor(h), f = h - i;
    const p = v*(1-s), q = v*(1-s*f), tt = v*(1-s*(1-f));
    const map = [[v,tt,p],[q,v,p],[p,v,tt],[p,q,v],[tt,p,v],[v,p,q]][i];
    return [Math.round(map[0]*255), Math.round(map[1]*255), Math.round(map[2]*255)];
  }

  function previewRgb(key) {
    const fx = state.dump.led[0];
    const br = clamp(state.dump.led[9] || 5, 1, 5) / 5;
    if (fx === 0x00) return [0, 0, 0];
    if (fx === CUSTOM_FX || fx === 0x14) {
      const c = getPerKeyRgb(key.id);
      return [Math.round(c[0]*br), Math.round(c[1]*br), Math.round(c[2]*br)];
    }
    if (fx === 0x08 || fx === 0x06 || state.ledLocalRainbow) {
      const c = hsvRgb(key.x / BOARD_W * 0.85, 0.85, 1);
      return [Math.round(c[0]*br), Math.round(c[1]*br), Math.round(c[2]*br)];
    }
    return [Math.round(state.ledLocalColor[0]*br), Math.round(state.ledLocalColor[1]*br), Math.round(state.ledLocalColor[2]*br)];
  }

  function renderBoardVisuals() {
    if (!state.dump) return;
    const tab = state.tab;
    for (const [id, entry] of keyEls) {
      const { el, inner, lbl, sub, bar, key } = entry;
      el.className = `key${key.isMod ? " mod" : ""}${key.label.length >= 4 ? " long" : ""}`;
      inner.style.background = "";
      inner.style.borderColor = "";
      lbl.style.color = "";
      sub.style.color = "";
      sub.textContent = "";
      bar.classList.add("hidden");

      if (tab !== "lighting" && state.selected.has(id)) el.classList.add("sel");

      const s = state.sensors.get(id);
      const mm = displayTravelMm(s);

      if (tab === "actuation") {
        const rt = decodeRt(id);
        sub.textContent = (rt.act / 100).toFixed(2);
        if (state.streamMode === "sim" && mm > 0.15) {
          el.classList.add("pressed");
          bar.classList.remove("hidden");
        }
      } else if (tab === "keymap" || tab === "advanced") {
        const buf = tab === "keymap" && state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys;
        const b = decodeBinding(buf, id);
        if (b.type !== "default" && (tab !== "advanced" || ["socd","rs","dks","mt","tgl"].includes(b.type))) {
          sub.textContent = bindingLabel(b) || "";
          if (["socd","rs","dks","mt","tgl"].includes(b.type)) el.classList.add("adv");
        }
      } else if (tab === "lighting") {
        const [r, g, b] = previewRgb(key);
        if (r === 0 && g === 0 && b === 0) {
          inner.style.background = "#1f2937";
          inner.style.borderColor = "#111827";
          lbl.style.color = "#9ca3af";
        } else {
          inner.style.background = `rgb(${r},${g},${b})`;
          inner.style.borderColor = "rgba(0,0,0,0.2)";
          const lum = r * 0.299 + g * 0.587 + b * 0.114;
          lbl.style.color = lum > 145 ? "#111827" : "#ffffff";
        }
      } else if (tab === "calibration") {
        if (s) {
          const drift = Math.abs(s.rest_adc - s.live_adc);
          if (!s.calibrated) el.classList.add("cal-warn");
          else if (mm < 0.05 && drift > 12) el.classList.add("cal-bad");
          else el.classList.add("cal-ok");
          // Show numbers ONLY while the key is actively pressed so 82 keys don't flicker!
          if (state.streamMode === "calib" && mm > 0.20) {
            sub.textContent = mm.toFixed(1);
            bar.classList.remove("hidden");
          }
        }
      }
    }

    const selRead = $("selection-readout");
    if (tab === "lighting") {
      selRead.textContent = state.lang === "ru" ? "Клик/протяжка — покрасить клавишу" : "Click or drag to paint keys";
    } else if (state.selected.size === 0) {
      selRead.textContent = state.lang === "ru" ? "Все 82 клавиши" : "All 82 keys";
    } else if (state.selected.size === 1) {
      selRead.textContent = KEY_BY_ID.get(primaryKeyId())?.label || "?";
    } else {
      selRead.textContent = `${state.selected.size}`;
    }
  }

  function renderMonitor() {
    if (!state.dump) return;
    const keyId = state.streamMode === "sim" ? state.liveKeyId : primaryKeyId();
    const k = KEY_BY_ID.get(keyId) || KEYS[32];
    const rt = decodeRt(keyId);
    const s = state.sensors.get(keyId);
    const maxMm = (s?.stroke_dmm || state.limits.travel / 10) / 10;
    const mm = state.streamMode === "sim" ? displayTravelMm(s) : 0;

    $("mon-key").textContent = k.label;
    $("mon-mm").textContent = mm.toFixed(2);
    $("mon-unit").textContent = `${t("unit")} / ${maxMm.toFixed(1)}`;
    $("mon-state").textContent = state.streamMode === "sim"
      ? (mm > 0.15 ? (state.lang === "ru" ? "Нажата" : "Pressed") : t("idle"))
      : (state.lang === "ru" ? "На паузе" : "Paused");
    $("mon-meta").textContent = s ? `ADC: ${s.live_adc} (${s.rest_adc} → ${s.bottom_adc})` : "";

    $("meter-fill").style.height = `${clamp(mm / maxMm, 0, 1) * 100}%`;
    const actMm = rt.act / 100;
    $("meter-line").style.top = `${clamp(actMm / maxMm, 0, 1) * 100}%`;
    $("meter-act-lbl").textContent = actMm.toFixed(2);

    $("btn-stream-toggle").textContent = state.streamMode === "sim" ? t("pause") : t("resume");
  }

  function updateSaveButtons() {
    const map = [
      ["btn-save-rt", state.dirty.rt, "actuation"],
      ["btn-save-led", state.dirty.led || state.dirty.colors, "lighting"],
      ["btn-save-km", state.dirty.keys || state.dirty.fn, "keymap"],
      ["btn-save-mac", state.dirty.macros, "macros"],
      ["btn-save-adv", state.dirty.dks || state.dirty.keys, "advanced"],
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
    $("lbl-act-scope").textContent = state.selected.size === 0
      ? (state.lang === "ru" ? "Выбраны: все 82 клавиши" : "Selected: all 82 keys")
      : state.selected.size === 1
        ? `${state.lang === "ru" ? "Выбрана" : "Selected"}: ${KEY_BY_ID.get(id)?.label}`
        : `${state.lang === "ru" ? "Выбрано" : "Selected"}: ${state.selected.size}`;
    const u = t("unit");
    $("slider-act").min = L.actuation_min; $("slider-act").max = L.actuation_max; $("slider-act").value = rt.act;
    $("val-act").textContent = `${(rt.act / 100).toFixed(2)} ${u}`;
    const rtOn = rt.press > 0 && rt.rel > 0;
    $("chk-rt").checked = rtOn;
    $("slider-press").min = L.sens_min; $("slider-press").max = L.sens_max; $("slider-press").value = Math.max(L.sens_min, rt.press); $("slider-press").disabled = !rtOn;
    $("slider-rel").min = L.sens_min; $("slider-rel").max = L.sens_max; $("slider-rel").value = Math.max(L.sens_min, rt.rel); $("slider-rel").disabled = !rtOn;
    $("val-press").textContent = rtOn ? `${(rt.press / 100).toFixed(2)} ${u}` : "—";
    $("val-rel").textContent = rtOn ? `${(rt.rel / 100).toFixed(2)} ${u}` : "—";
    $("chk-cont").checked = !!(rt.flags & 1);
    $("chk-bopt").checked = !!(rt.flags & 2);
    $("chk-ramp").checked = !!(rt.flags & 4);
    $("num-sw").value = rt.sw;
    renderMonitor();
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
        state.dirty.led = true;
        updateSaveButtons(); renderLighting(); renderBoardVisuals();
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
    $("sel-color-order").value = state.colorOrder;

    const sw = $("brush-swatches"); sw.innerHTML = "";
    for (const hex of SWATCHES) {
      const d = document.createElement("button");
      d.className = "swatch";
      d.style.background = hex;
      d.title = hex === "#000000" ? (state.lang === "ru" ? "Выкл (чёрный)" : "Off (black)") : hex;
      d.onclick = () => {
        state.brushRgb = hexToRgb(hex);
        $("brush-color").value = hex;
        $("brush-hex").value = hex;
      };
      sw.appendChild(d);
    }
  }

  function renderKeymap() {
    const buf = state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys;
    $("km-base").classList.toggle("active", state.kmLayer === "base");
    $("km-fn").classList.toggle("active", state.kmLayer === "fn");
    $("km-fn-warn").classList.toggle("hidden", state.kmLayer !== "fn");
    const id = primaryKeyId();
    const cur = decodeBinding(buf, id);
    $("km-current").textContent = `${KEY_BY_ID.get(id)?.label || "?"} → ${bindingLabel(cur) || t("defLbl")}`;
    $("btn-km-swap").disabled = state.selected.size !== 2;

    const modHost = $("km-mods");
    modHost.innerHTML = `<span class="muted">${state.lang === "ru" ? "Модификаторы:" : "Mods:"}</span>`;
    for (const [label, bit] of MOD_MASKS) {
      const btn = document.createElement("button");
      btn.className = `chip${state.kmMods & bit ? " active" : ""}`;
      btn.textContent = label;
      btn.onclick = () => { state.kmMods ^= bit; renderKeymap(); };
      modHost.appendChild(btn);
    }

    const q = $("km-search").value.trim().toLowerCase();
    const picker = $("km-picker"); picker.innerHTML = "";
    const sections = state.lang === "ru"
      ? [["Клавиши", SINGLE_HID, "key"],["Медиа", MEDIA_KEYS, "media"],["Мышь", MOUSE_KEYS, "mouse"],["Колесо", WHEEL_KEYS, "wheel"]]
      : [["Keys", SINGLE_HID, "key"],["Media", MEDIA_KEYS, "media"],["Mouse", MOUSE_KEYS, "mouse"],["Wheel", WHEEL_KEYS, "wheel"]];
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
          updateSaveButtons(); renderKeymap(); renderBoardVisuals();
        };
        row.appendChild(b);
      }
      g.appendChild(row); picker.appendChild(g);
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
    const keyOpts = (sel) => KEYS.filter(k => k.hid !== 0).map(k => `<option value="${k.id}"${k.id === sel ? " selected" : ""}>${k.label}</option>`).join("");
    const hidOpts = (sel) => `<option value="0">—</option>` + SINGLE_HID.map(([l,c]) => `<option value="${c}"${c === sel ? " selected" : ""}>${l}</option>`).join("");

    if (state.advMode === "socd" || state.advMode === "rs") {
      const isSocd = state.advMode === "socd";
      const modes = state.lang === "ru"
        ? [[3,"Последняя нажатая"],[1,"Приоритет 1-й"],[2,"Приоритет 2-й"],[4,"Нейтрально"]]
        : [[3,"Last input wins"],[1,"Key 1 priority"],[2,"Key 2 priority"],[4,"Neutral"]];
      ed.innerHTML = `
        <div class="row wrap gap8 mb8">
          <label class="muted">1:</label><select id="adv-k1" class="inp">${keyOpts(state.advPair1)}</select>
          <label class="muted">2:</label><select id="adv-k2" class="inp">${keyOpts(state.advPair2)}</select>
        </div>
        ${isSocd ? `<div class="col gap6 mb10">${modes.map(([v,lbl]) => `<label class="chk"><input type="radio" name="socdm" value="${v}"${state.advSocdMode===v?" checked":""}/><span>${lbl}</span></label>`).join("")}</div>` : `<p class="hint mb10">${state.lang==="ru"?"Срабатывает клавиша, которая нажата глубже.":"Outputs whichever key is pressed deeper."}</p>`}
        <button class="btn btn-blue" id="btn-adv-add">${t("addPair")}</button>`;
      $("adv-k1").onchange = e => state.advPair1 = +e.target.value;
      $("adv-k2").onchange = e => state.advPair2 = +e.target.value;
      if (isSocd) ed.querySelectorAll('input[name="socdm"]').forEach(r => r.onchange = () => state.advSocdMode = +r.value);
      $("btn-adv-add").onclick = () => {
        if (state.advPair1 === state.advPair2) return showToast(state.lang==="ru"?"Выберите две разные клавиши":"Pick two different keys", true);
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
        <div class="row mb8"><label class="muted">${state.lang==="ru"?"Клавиша:":"Key:"}</label><select id="dks-phys" class="inp">${keyOpts(state.advDksKey)}</select></div>
        <div class="row wrap gap8 mb8">${["↓","Дно","↑","Выход"].map((s,i)=>`<label class="muted">${s}<br><input type="number" step="0.1" min="0.1" max="3.4" value="${(state.advDks.points[i]/10).toFixed(1)}" class="inp num-sm dks-pt" data-i="${i}"/></label>`).join("")}</div>
        <table class="dks-table"><thead><tr><th></th><th>↓</th><th>Дно</th><th>↑</th><th>Выход</th></tr></thead><tbody>
        ${[0,1,2,3].map(m => `<tr><td><select class="inp dks-k" data-m="${m}">${hidOpts(state.advDks.keys[m])}</select></td>
          ${[0,1,2,3].map(j => { const v = state.advDks.actions[m][j]; return `<td><button class="dks-cell ${v===1?"tap":v===2?"hold":""}" data-m="${m}" data-j="${j}">${v===1?"TAP":v===2?"HOLD":"—"}</button></td>`; }).join("")}</tr>`).join("")}
        </tbody></table>
        <button class="btn btn-blue mt10" id="btn-adv-add">${t("addDks")}</button>`;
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
        for (let s = 1; s < 64; s++) { const o = s * 16; if (!state.dump.dks.slice(o, o + 4).some(v => v !== 0)) { slot = s; break; } }
        if (!slot) return showToast("DKS limit reached", true);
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
        <div class="row wrap gap8 mb8"><select id="mt-phys" class="inp">${keyOpts(state.advMtKey)}</select>
        <span class="muted">Hold:</span><select id="mt-hold" class="inp">${hidOpts(state.advMtHold)}</select>
        <span class="muted">Tap:</span><select id="mt-tap" class="inp">${hidOpts(state.advMtTap)}</select></div>
        <div class="field"><div class="field-top"><label>${state.lang==="ru"?"Удержание":"Hold delay"}</label><strong id="mt-ms-v">${state.advMtMs} ms</strong></div>
        <input type="range" id="mt-ms" min="10" max="1000" step="10" value="${state.advMtMs}" /></div>
        <button class="btn btn-blue" id="btn-adv-add">${t("addMt")}</button>`;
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
        <div class="row wrap gap8 mb10"><select id="tgl-phys" class="inp">${keyOpts(state.advTglKey)}</select>
        <span class="muted">→</span><select id="tgl-code" class="inp">${hidOpts(state.advTglCode)}</select></div>
        <button class="btn btn-blue" id="btn-adv-add">${t("addTgl")}</button>`;
      $("tgl-phys").onchange = e => state.advTglKey = +e.target.value;
      $("tgl-code").onchange = e => state.advTglCode = +e.target.value;
      $("btn-adv-add").onclick = () => {
        clearAdvancedFor([state.advTglKey]);
        setBinding(state.dump.keys, state.advTglKey, { type: "tgl", code: state.advTglCode });
        state.dirty.keys = true; updateSaveButtons(); renderAdvanced(); renderBoardVisuals();
      };
    }

    const list = $("adv-list");
    list.innerHTML = entries.length ? "" : `<div class="muted">${state.lang==="ru"?"Пока нет привязок.":"No bindings yet."}</div>`;
    for (const e of entries) {
      const row = document.createElement("div"); row.className = "list-item";
      const kStr = e.ids.map(i => KEY_BY_ID.get(i)?.label || i).join(" ↔ ");
      const desc = e.b.type === "socd" ? `SOCD (${e.b.mode})` : e.b.type === "rs" ? "Rappy Snappy"
        : e.b.type === "dks" ? `DKS #${e.b.slot}` : e.b.type === "mt" ? `MT ${HID_NAMES.get(e.b.hold)||""}/${HID_NAMES.get(e.b.tap)||""} ${e.b.ms}ms`
        : `TGL ${HID_NAMES.get(e.b.code)||""}`;
      row.innerHTML = `<span><strong>${kStr}</strong> · <span class="muted">${desc}</span></span>`;
      const del = document.createElement("button"); del.className = "btn btn-sm"; del.textContent = t("remove");
      del.onclick = () => { clearAdvancedFor(e.ids); state.dirty.keys = true; state.dirty.dks = true; updateSaveButtons(); renderAdvanced(); renderBoardVisuals(); };
      row.appendChild(del); list.appendChild(row);
    }
  }

  function renderMacros() {
    const info = decodeInfo(state.dump.info);
    const cap = Math.min(info.macroCap || MACRO_REGION, MACRO_REGION);
    const used = macroBytesUsed(state.macros);
    $("mac-mem-text").textContent = `${used} / ${cap} ${state.lang==="ru"?"Б":"B"} · ${state.macros.length}/${MACRO_MAX}`;

    const list = $("mac-list"); list.innerHTML = "";
    state.macros.forEach((m, i) => {
      const name = state.macroNames[i] || `Macro #${i+1}`;
      const row = document.createElement("div");
      row.className = `list-item${state.macSel === i ? " active" : ""}`;
      row.innerHTML = `<span style="cursor:pointer;flex:1"><strong>M${i+1}</strong> ${name} <span class="muted">(${m.length})</span></span>`;
      row.firstChild.onclick = () => { state.macSel = i; renderMacros(); };
      const del = document.createElement("button"); del.className = "btn btn-sm"; del.textContent = "×";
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
      row.appendChild(del); list.appendChild(row);
    });

    const cur = state.macros[state.macSel];
    $("mac-name-input").value = state.macroNames[state.macSel] || "";
    $("btn-mac-rec").textContent = state.macRec ? t("stopRec") : t("rec");
    $("btn-mac-rec").classList.toggle("btn-danger", state.macRec);
    const isM = $("mac-add-mouse").checked;
    $("mac-add-code").innerHTML = (isM ? MOUSE_KEYS : SINGLE_HID).map(([l,c]) => `<option value="${c}">${l}</option>`).join("");
    $("mac-bind-rep").classList.toggle("hidden", $("mac-bind-mode").value !== "1");

    const evHost = $("mac-events"); evHost.innerHTML = "";
    if (cur) {
      cur.forEach((e, idx) => {
        const lbl = e.mouse ? (MOUSE_NAMES.get(e.code) || `Btn${e.code}`) : (HID_NAMES.get(e.code) || hex2(e.code));
        const row = document.createElement("div"); row.className = "list-item";
        row.innerHTML = `<span class="mono">${idx} ${e.down?"↓":"↑"} <b>${lbl}</b></span>`;
        const right = document.createElement("div"); right.className = "row gap4";
        const dIn = document.createElement("input"); dIn.type = "number"; dIn.value = e.delay; dIn.className = "inp num-sm";
        dIn.onchange = () => { e.delay = clamp(+dIn.value, 0, 65535); state.dirty.macros = true; updateSaveButtons(); };
        const rm = document.createElement("button"); rm.className = "btn btn-sm"; rm.textContent = "×";
        rm.onclick = () => { cur.splice(idx, 1); state.dirty.macros = true; updateSaveButtons(); renderMacros(); };
        right.append(dIn, rm); row.appendChild(right); evHost.appendChild(row);
      });
    }
  }

  function renderCalibration() {
    const uncal = KEYS.filter(k => state.sensors.has(k.id) && !state.sensors.get(k.id).calibrated);
    const calCnt = KEYS.filter(k => state.sensors.get(k.id)?.calibrated).length;
    $("cal-summary").textContent = state.sensors.size === 0
      ? (state.lang === "ru" ? "Нажмите «Начать калибровку», чтобы проверить все 82 клавиши." : "Press Start calibration to scan all 82 keys.")
      : `${calCnt} / 82 ${state.lang === "ru" ? "откалибровано" : "calibrated"}`;

    const unEl = $("cal-uncal-list");
    if (uncal.length > 0) {
      unEl.classList.remove("hidden");
      unEl.textContent = `${state.lang === "ru" ? "Не откалиброваны:" : "Not calibrated:"} ${uncal.map(k => k.label).join(", ")}`;
    } else unEl.classList.add("hidden");

    const btn = $("btn-cal-toggle");
    btn.textContent = state.streamMode === "calib" ? t("calFinish") : t("calStart");
    btn.className = state.streamMode === "calib" ? "btn btn-danger" : "btn btn-blue";

    const id = primaryKeyId();
    const s = state.sensors.get(id);
    $("cal-key-title").textContent = `${state.lang === "ru" ? "Клавиша" : "Key"} ${KEY_BY_ID.get(id)?.label || "?"}`;
    $("cal-packets").textContent = state.calPackets ? `${state.calPackets} pkt` : "";
    $("cal-st").textContent = !s ? "—" : s.calibrated ? t("calOk") : t("calUn");
    $("cal-trv").textContent = s ? `${displayTravelMm(s).toFixed(2)} / ${(s.stroke_dmm/10).toFixed(1)}` : "—";
    $("cal-rest").textContent = s ? s.rest_adc : "—";
    $("cal-bot").textContent = s ? s.bottom_adc : "—";
    $("cal-live").textContent = s ? s.live_adc : "—";
    $("cal-drift").textContent = s ? `${s.rest_adc - s.live_adc >= 0 ? "+" : ""}${s.rest_adc - s.live_adc}` : "—";
  }

  function renderProfiles() {
    const pl = $("prof-list");
    pl.innerHTML = state.profiles.length ? "" : `<div class="muted">${state.lang==="ru"?"Профилей пока нет.":"No saved profiles yet."}</div>`;
    for (const p of state.profiles) {
      const r = document.createElement("div"); r.className = "list-item";
      r.innerHTML = `<div><strong>${p.name}</strong><div class="muted">${p.created_at || ""}</div></div>`;
      const act = document.createElement("div"); act.className = "row gap4";
      const ap = document.createElement("button"); ap.className = "btn btn-blue btn-sm"; ap.textContent = t("apply");
      ap.onclick = () => post({ cmd: "apply_profile", name: p.name });
      const ex = document.createElement("button"); ex.className = "btn btn-sm"; ex.textContent = "JSON";
      ex.onclick = () => post({ cmd: "export_profile", name: p.name });
      const dl = document.createElement("button"); dl.className = "btn btn-sm"; dl.textContent = "×";
      dl.onclick = () => post({ cmd: "delete_profile", name: p.name });
      act.append(ap, ex, dl); r.appendChild(act); pl.appendChild(r);
    }

    const bl = $("bkp-list");
    bl.innerHTML = state.backups.length ? "" : `<div class="muted">${state.lang==="ru"?"Создаются автоматически при подключении и сбросах.":"Created automatically on connect and resets."}</div>`;
    for (const b of state.backups) {
      const r = document.createElement("div"); r.className = "list-item";
      r.innerHTML = `<div><strong>${b.label}</strong><div class="muted">${b.created_at || ""}</div></div>`;
      const rs = document.createElement("button"); rs.className = "btn btn-sm"; rs.textContent = t("restore");
      rs.onclick = () => post({ cmd: "restore_backup", path: b.path });
      r.appendChild(rs); bl.appendChild(r);
    }
  }

  function renderSystem() {
    const s = state.dump.settings;
    $("poll-rates").querySelectorAll("button").forEach(b => b.classList.toggle("active", +b.dataset.poll === s[5]));
    $("slider-sleep").value = s[3];
    $("val-sleep").textContent = s[3] === 0 ? (state.lang==="ru"?"Выкл":"Off") : `${s[3]} ${state.lang==="ru"?"мин":"min"}`;
    $("slider-dz-top").value = s[8];
    $("val-dz-top").textContent = `${(s[8]/100).toFixed(2)} ${t("unit")}`;
    $("slider-dz-bot").value = s[9];
    $("val-dz-bot").textContent = `${(s[9]/100).toFixed(2)} ${t("unit")}`;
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
      ? `${hex2(state.meta.vid>>8)}${hex2(state.meta.vid&0xFF)}:${hex2(state.meta.pid>>8)}${hex2(state.meta.pid&0xFF)} · FW v${info.fw} · macroCap ${info.macroCap}B · tftFrames=${info.tftFrames}`
      : "—";

    const regHost = $("diag-regions"); regHost.innerHTML = "";
    for (const [key, label] of [["info","info"],["settings","settings"],["keys","keys"],["led","led"],["colors","colors"],["macros","macros"],["fn_layer","fn"],["rt","rt"],["dks","dks"]]) {
      const b = document.createElement("button");
      b.className = `chip${state.diagRegion === key ? " active" : ""}`;
      b.textContent = label;
      b.onclick = () => { state.diagRegion = key; renderSystem(); };
      regHost.appendChild(b);
    }
    const bytes = state.dump[state.diagRegion] || [];
    let hex = "";
    for (let i = 0; i < Math.min(bytes.length, 256); i += 16) {
      const sl = bytes.slice(i, i + 16);
      hex += `${i.toString(16).toUpperCase().padStart(4,"0")}  ${sl.map(hex2).join(" ")}\n`;
    }
    $("diag-hex").textContent = hex || "(empty)";
    $("raw-log").textContent = state.rawLog.slice(0, 6).join("\n");
  }

  function applyLocalization() {
    document.querySelectorAll("#lang-toggle button").forEach(b => b.classList.toggle("active", b.dataset.lang === state.lang));
    document.querySelectorAll("#nav-tabs .tab").forEach(b => b.textContent = t("tabs")[b.dataset.tab]);
    const map = {
      "btn-reload":"reload","grp-all":"all","grp-arrows":"arrows","grp-alphas":"alphas","grp-mods":"mods","grp-nav":"nav","grp-clear":"clear",
      "lbl-act-title":"actTitle","lbl-act-point":"actPoint","lbl-rt-on":"rtOn","lbl-rt-link":"rtLink","lbl-rt-press":"rtPress","lbl-rt-rel":"rtRel","lbl-cont":"cont","lbl-bopt":"bopt",
      "lbl-monitor-title":"monTitle","lbl-monitor-sub":"monSub",
      "lbl-led-fx":"ledFx","lbl-led-br":"ledBr","lbl-led-spd":"ledSpd","lbl-led-rb":"ledRb","lbl-fx-col":"fxCol",
      "lbl-perkey":"perKey","lbl-perkey-sub":"perKeySub","lbl-fill":"fill","fill-all":"all","fill-arrows":"arrows","fill-mods":"mods","fill-off":"fillOff",
      "lbl-grad":"grad","btn-grad-apply":"apply","lbl-order":"order","btn-rgb-test":"rgbTest","lbl-rgb-help":"rgbHelp",
      "lbl-km-title":"kmTitle","km-base":"base","km-fn":"fn","btn-km-swap":"swap2","btn-km-reset-key":"resetKey","btn-km-reset-layer":"resetLayer","km-fn-warn":"fnWarn",
      "lbl-mac-title":"macTitle","lbl-mac-list":"macList","btn-mac-new":"macNew","lbl-mac-name":"macName","btn-mac-clear":"macClear",
      "lbl-mac-add":"macAdd","lbl-mac-mouse":"mouse","btn-mac-add":"macAddBtn","lbl-mac-norm":"macNorm","btn-mac-norm":"apply","lbl-mac-bind":"macBind","btn-mac-bind":"macBindBtn","lbl-mac-steps":"macSteps",
      "mac-mode-0":"m0","mac-mode-1":"m1","mac-mode-2":"m2",
      "lbl-adv-title":"advTitle","lbl-adv-list":"advList",
      "lbl-cal-title":"calTitle","btn-cal-clear":"calClear","cal-hint":"calHint","lg-ok":"calOk","lg-un":"calUn","lg-dr":"calDr",
      "cal-l-st":"calSt","cal-l-trv":"calTrv","cal-l-rest":"calRest","cal-l-bot":"calBot","cal-l-live":"calLive","cal-l-drift":"calDrift",
      "lbl-prof-title":"profTitle","lbl-bkp-title":"bkpTitle","btn-prof-save":"saveCur","btn-prof-import":"imp","btn-prof-folder":"folder","btn-bkp-refresh":"refresh","btn-bkp-folder":"folder",
      "lbl-hw-title":"hwTitle","lbl-poll":"poll","lbl-sleep":"sleep","lbl-dz-top":"dzTop","lbl-dz-bot":"dzBot","lbl-stab":"stab","lbl-adap":"adap","lbl-wake":"wake","lbl-reset":"resetLbl",
      "rst-keys":"rstKeys","rst-rgb":"rstRgb","rst-mac":"rstMac","rst-cal":"rstCal","rst-all":"rstAll",
      "lbl-app-title":"appTitle","lbl-autobkp":"autoBkp","lbl-tray":"tray","lbl-autostart":"autostart","lbl-autoupdate":"autoUpd",
      "btn-check-update":"checkUpd","lbl-diag-title":"diagTitle","btn-copy-report":"copyRep","btn-raw-send":"send",
      "empty-title":"emptyTitle","empty-desc":"emptyDesc","btn-retry":"retry","btn-open-demo":"openDemo",
    };
    for (const [id, key] of Object.entries(map)) { const el = $(id); if (el) el.textContent = t(key); }
    $("km-search").placeholder = t("kmFilter");
    $("prof-name").placeholder = t("profPh");
  }

  function renderAll() {
    applyLocalization();
    $("empty-state").classList.toggle("hidden", state.connected);
    $("app-content").classList.toggle("hidden", !state.connected);
    const showBoard = state.connected && ["actuation","lighting","keymap","advanced","calibration"].includes(state.tab);
    $("board-stage").classList.toggle("hidden", !showBoard);
    document.querySelectorAll("#nav-tabs .tab").forEach(b => b.classList.toggle("active", b.dataset.tab === state.tab));
    document.querySelectorAll(".pane").forEach(p => p.classList.toggle("active", p.id === `pane-${state.tab}`));

    const dot = $("status-dot"), st = $("status-text");
    if (state.connected && state.meta) {
      const info = decodeInfo(state.dump.info);
      const poll = state.dump.settings[5] === 6 ? "8000 Hz" : state.dump.settings[5] === 5 ? "4000 Hz" : "1000 Hz";
      dot.className = `dot ${state.meta.is_demo ? "demo" : "online"}`;
      st.textContent = state.meta.is_demo ? "DEMO" : `v${info.fw} · ${poll}`;
    } else {
      dot.className = "dot";
      st.textContent = state.lang === "ru" ? "Подключение…" : "Connecting…";
    }

    if (!state.connected || !state.dump) return;
    renderBoardVisuals();
    updateSaveButtons();
    if (state.tab === "actuation") renderActuation();
    else if (state.tab === "lighting") renderLighting();
    else if (state.tab === "keymap") renderKeymap();
    else if (state.tab === "macros") renderMacros();
    else if (state.tab === "advanced") renderAdvanced();
    else if (state.tab === "calibration") renderCalibration();
    else if (state.tab === "profiles") renderProfiles();
    else if (state.tab === "system") renderSystem();
  }

  function convertColorsForWire(buf, order) {
    const out = buf.slice();
    for (let id = 0; id < 126; id++) {
      const o = id * 4;
      if (o + 4 > out.length) break;
      if (out[o] === 0 && out[o+1] === 0 && out[o+2] === 0 && out[o+3] === 0) continue;
      const w = toWire([out[o+1], out[o+2], out[o+3]], order);
      out[o+1] = w[0]; out[o+2] = w[1]; out[o+3] = w[2];
    }
    return out;
  }

  function convertColorsFromWire(buf, order) {
    const out = buf.slice();
    for (let id = 0; id < 126; id++) {
      const o = id * 4;
      if (o + 4 > out.length) break;
      const rgb = fromWire([out[o+1] || 0, out[o+2] || 0, out[o+3] || 0], order);
      out[o+1] = rgb[0]; out[o+2] = rgb[1]; out[o+3] = rgb[2];
    }
    return out;
  }

  const osDark = window.matchMedia("(prefers-color-scheme: dark)");
  const isDark = () => state.cfg.dark_mode ?? osDark.matches;

  function applyTheme() {
    document.documentElement.dataset.theme = isDark() ? "dark" : "light";
    const b = $("btn-theme");
    if (b) b.textContent = isDark() ? "☀" : "☾";
  }

  function addThemeButton() {
    const b = document.createElement("button");
    b.id = "btn-theme";
    b.className = "btn btn-sm";
    b.onclick = () => {
      state.cfg.dark_mode = !isDark();
      applyTheme();
      post({ cmd: "save_cfg", patch: { dark_mode: state.cfg.dark_mode } });
    };
    document.querySelector(".header-right").appendChild(b);
    osDark.addEventListener("change", applyTheme);
    applyTheme();
  }

  function wireControls() {
    document.querySelectorAll("#nav-tabs .tab").forEach(b => b.onclick = () => {
      state.tab = b.dataset.tab;
      if (state.tab === "profiles") post({ cmd: "list_profiles" });
      ensureStreamForTab();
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

    document.querySelectorAll("#group-bar .chip").forEach(b => b.onclick = () => {
      const g = b.dataset.group;
      state.selected.clear();
      if (g !== "clear") for (const id of (GROUPS[g] || [])) state.selected.add(id);
      renderAll();
    });

    // Actuation
    document.querySelectorAll("#rt-presets .chip").forEach(b => b.onclick = () => {
      const presets = { fps:[10,8,8,1], cs2:[30,12,12,1], balanced:[120,20,20,1], typing:[180,0,0,0], safe:[240,0,0,0] };
      const [act, press, rel, flags] = presets[b.dataset.preset];
      for (const id of getSelectedIds()) writeRtKey(id, { act, press, rel, flags });
      state.dirty.rt = true; renderAll();
    });
    const setAct = (val) => { for (const id of getSelectedIds()) writeRtKey(id, { act: val }); state.dirty.rt = true; updateSaveButtons(); renderActuation(); renderBoardVisuals(); };
    const setPr = (val) => { const link = $("chk-rt-link").checked; for (const id of getSelectedIds()) writeRtKey(id, link ? { press: val, rel: val } : { press: val }); state.dirty.rt = true; updateSaveButtons(); renderActuation(); renderBoardVisuals(); };
    const setRl = (val) => { const link = $("chk-rt-link").checked; for (const id of getSelectedIds()) writeRtKey(id, link ? { press: val, rel: val } : { rel: val }); state.dirty.rt = true; updateSaveButtons(); renderActuation(); renderBoardVisuals(); };
    $("slider-act").oninput = e => setAct(+e.target.value);
    $("slider-press").oninput = e => setPr(+e.target.value);
    $("slider-rel").oninput = e => setRl(+e.target.value);
    document.querySelectorAll(".step-btn").forEach(b => b.onclick = () => {
      const tgt = b.dataset.target, d = +b.dataset.delta;
      const el = tgt === "act" ? $("slider-act") : tgt === "press" ? $("slider-press") : $("slider-rel");
      const next = clamp(+el.value + d, +el.min, +el.max);
      if (tgt === "act") setAct(next); else if (tgt === "press") setPr(next); else setRl(next);
    });
    $("chk-rt").onchange = e => {
      const def = state.limits.sens_default;
      for (const id of getSelectedIds()) writeRtKey(id, { press: e.target.checked ? def : 0, rel: e.target.checked ? def : 0 });
      state.dirty.rt = true; renderAll();
    };
    const bindFlag = (id, bit) => $(id).onchange = e => {
      for (const k of getSelectedIds()) { const cur = decodeRt(k); writeRtKey(k, { flags: e.target.checked ? (cur.flags | bit) : (cur.flags & ~bit) }); }
      state.dirty.rt = true; updateSaveButtons();
    };
    bindFlag("chk-cont", 1); bindFlag("chk-bopt", 2); bindFlag("chk-ramp", 4);
    $("num-sw").onchange = e => { for (const k of getSelectedIds()) writeRtKey(k, { sw: clamp(+e.target.value, 0, 15) }); state.dirty.rt = true; updateSaveButtons(); };
    $("btn-save-rt").onclick = () => {
      post({ cmd: "write_region", kind: "Rt", data: state.dump.rt, commit: true });
    };
    $("btn-stream-toggle").onclick = () => {
      if (state.streamMode === "sim") {
        state.simPausedByUser = true;
        post({ cmd: "set_stream", mode: "off" });
      } else {
        state.simPausedByUser = false;
        post({ cmd: "set_stream", mode: "sim" });
      }
    };

    // Lighting
    $("slider-br").oninput = e => { state.dump.led[9] = +e.target.value; $("val-br").textContent = `${e.target.value} / 5`; state.dirty.led = true; updateSaveButtons(); renderBoardVisuals(); };
    $("slider-spd").oninput = e => { state.dump.led[10] = +e.target.value; $("val-spd").textContent = `${e.target.value} / 5`; state.dirty.led = true; updateSaveButtons(); };
    $("led-dir").querySelectorAll("button").forEach(b => b.onclick = () => { state.dump.led[11] = +b.dataset.dir; state.dirty.led = true; renderLighting(); updateSaveButtons(); });
    $("chk-rainbow").onchange = e => { state.ledLocalRainbow = e.target.checked; state.dump.led[8] = e.target.checked ? 1 : 0; state.dirty.led = true; updateSaveButtons(); renderBoardVisuals(); };
    $("led-color").oninput = e => {
      const rgb = hexToRgb(e.target.value); if (!rgb) return;
      state.ledLocalColor = rgb; state.dirty.led = true; updateSaveButtons(); renderBoardVisuals();
    };
    $("brush-color").oninput = e => { const rgb = hexToRgb(e.target.value); if (rgb) { state.brushRgb = rgb; $("brush-hex").value = e.target.value.toUpperCase(); } };
    $("brush-hex").oninput = e => { const rgb = hexToRgb(e.target.value); if (rgb) { state.brushRgb = rgb; $("brush-color").value = rgbToHex(...rgb); } };
    document.querySelectorAll("[data-fill]").forEach(b => b.onclick = () => {
      const g = b.dataset.fill;
      const ids = g === "clear" ? ALL_IDS : (GROUPS[g] || ALL_IDS);
      const col = g === "clear" ? [0,0,0] : state.brushRgb;
      state.dump.led[0] = CUSTOM_FX; state.dirty.led = true; state.dirty.colors = true;
      for (const id of ids) setPerKeyRgb(id, col);
      updateSaveButtons(); renderLighting(); renderBoardVisuals();
    });
    $("btn-grad-apply").onclick = () => {
      const a = hexToRgb($("grad-a").value) || [37,99,235], b = hexToRgb($("grad-b").value) || [236,72,153];
      state.dump.led[0] = CUSTOM_FX; state.dirty.led = true; state.dirty.colors = true;
      for (const k of KEYS) {
        if (k.id >= 126) continue;
        const f = clamp(k.x / BOARD_W, 0, 1);
        setPerKeyRgb(k.id, [Math.round(a[0]+(b[0]-a[0])*f), Math.round(a[1]+(b[1]-a[1])*f), Math.round(a[2]+(b[2]-a[2])*f)]);
      }
      updateSaveButtons(); renderLighting(); renderBoardVisuals();
    };
    $("sel-color-order").onchange = e => {
      state.colorOrder = e.target.value;
      state.cfg.color_order = e.target.value;
      post({ cmd: "save_cfg", patch: { color_order: e.target.value } });
      showToast(state.lang === "ru" ? `Порядок ${e.target.value.toUpperCase()} — нажмите «Сохранить»` : `Order ${e.target.value.toUpperCase()} — press Save`);
    };
    $("btn-rgb-test").onclick = () => {
      // Write raw R (F1–F4), G (F5–F8), B (F9–F12) directly to hardware so user can verify channel order instantly.
      for (const k of KEYS) setPerKeyRgb(k.id, [0, 0, 0]);
      for (const id of [1,2,3,4]) setPerKeyRgb(id, [255, 0, 0]);
      for (const id of [5,6,7,8]) setPerKeyRgb(id, [0, 255, 0]);
      for (const id of [9,10,11,12]) setPerKeyRgb(id, [0, 0, 255]);
      state.dump.led[0] = CUSTOM_FX; state.dump.led[4] = 0xFF; state.dump.led[9] = 5; state.dump.led[14] = 0xAA; state.dump.led[15] = 0x55;
      post({ cmd: "write_region", kind: "Colors", data: state.dump.colors.slice(), commit: false });
      post({ cmd: "write_region", kind: "Led", data: state.dump.led.slice(), commit: true });
      renderLighting(); renderBoardVisuals();
      showToast(state.lang === "ru" ? "Тест записан: проверьте F1–F4 (R), F5–F8 (G), F9–F12 (B)" : "Test sent: check F1–F4 (R), F5–F8 (G), F9–F12 (B)");
    };
    $("btn-save-led").onclick = () => {
      const ledWire = state.dump.led.slice();
      const rgbW = toWire(state.ledLocalColor, state.colorOrder);
      ledWire[1] = rgbW[0]; ledWire[2] = rgbW[1]; ledWire[3] = rgbW[2];
      ledWire[4] = 0xFF; ledWire[14] = 0xAA; ledWire[15] = 0x55;
      if (state.dirty.colors || state.dump.led[0] === CUSTOM_FX || state.dump.led[0] === 0x14) {
        post({ cmd: "write_region", kind: "Colors", data: convertColorsForWire(state.dump.colors, state.colorOrder), commit: false });
      }
      post({ cmd: "write_region", kind: "Led", data: ledWire, commit: true });
    };

    // Keymap
    $("km-base").onclick = () => { state.kmLayer = "base"; renderAll(); };
    $("km-fn").onclick = () => { state.kmLayer = "fn"; renderAll(); };
    $("km-search").oninput = () => renderKeymap();
    $("btn-km-reset-key").onclick = () => { const buf = state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys; for (const id of getSelectedIds()) setBinding(buf, id, { type: "default" }); state.dirty[state.kmLayer === "fn" ? "fn" : "keys"] = true; renderAll(); };
    $("btn-km-reset-layer").onclick = () => { (state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys).fill(0); state.dirty[state.kmLayer === "fn" ? "fn" : "keys"] = true; renderAll(); };
    $("btn-km-swap").onclick = () => {
      if (state.selected.size !== 2) return;
      const [a, b] = Array.from(state.selected);
      const buf = state.kmLayer === "fn" ? state.dump.fn_layer : state.dump.keys;
      const ba = decodeBinding(buf, a), bb = decodeBinding(buf, b);
      setBinding(buf, a, bb.type === "default" ? { type: "key", mods: 0, code: KEY_BY_ID.get(b)?.hid || 0 } : bb);
      setBinding(buf, b, ba.type === "default" ? { type: "key", mods: 0, code: KEY_BY_ID.get(a)?.hid || 0 } : ba);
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
    $("btn-mac-new").onclick = () => { if (state.macros.length >= MACRO_MAX) return; state.macros.push([]); state.macroNames.push(`Macro #${state.macros.length}`); state.macSel = state.macros.length - 1; state.dirty.macros = true; updateSaveButtons(); renderMacros(); };
    $("mac-name-input").oninput = e => { state.macroNames[state.macSel] = e.target.value; };
    $("btn-mac-rec").onclick = () => { if (!state.macros[state.macSel]) { state.macros.push([]); state.macroNames.push("Macro #1"); state.macSel = 0; } state.macRec = !state.macRec; post({ cmd: "macro_record", active: state.macRec }); renderMacros(); };
    $("btn-mac-clear").onclick = () => { if (state.macros[state.macSel]) { state.macros[state.macSel] = []; state.dirty.macros = true; updateSaveButtons(); renderMacros(); } };
    $("mac-add-mouse").onchange = () => renderMacros();
    $("btn-mac-add").onclick = () => { const m = state.macros[state.macSel]; if (!m) return; const code = +$("mac-add-code").value, mouse = $("mac-add-mouse").checked, delay = clamp(+$("mac-add-delay").value, 0, 5000); m.push({ code, down: true, mouse, delay }, { code, down: false, mouse, delay }); state.dirty.macros = true; updateSaveButtons(); renderMacros(); };
    $("btn-mac-norm").onclick = () => { const m = state.macros[state.macSel]; if (!m) return; const ms = clamp(+$("mac-norm-ms").value, 0, 1000); m.forEach(e => e.delay = ms); state.dirty.macros = true; updateSaveButtons(); renderMacros(); };
    $("mac-bind-mode").onchange = () => renderMacros();
    $("btn-mac-bind").onclick = () => { if (!state.macros[state.macSel]) return; const mode = +$("mac-bind-mode").value, repeat = clamp(+$("mac-bind-rep").value, 1, 255); for (const id of getSelectedIds()) setBinding(state.dump.keys, id, { type: "macro", index: state.macSel, mode, repeat }); state.dirty.keys = true; updateSaveButtons(); showToast(state.lang==="ru"?"Макрос привязан — нажмите «Сохранить»":"Macro bound — press Save"); };
    $("btn-save-mac").onclick = () => { const enc = encodeMacrosToDump(state.macros); state.dump.macros = enc; post({ cmd: "save_macro_names", names: state.macroNames }); post({ cmd: "write_region", kind: "Macros", data: enc, commit: !state.dirty.keys }); if (state.dirty.keys) post({ cmd: "write_region", kind: "Keys", data: state.dump.keys, commit: true }); };

    // Calibration
    $("btn-cal-toggle").onclick = () => {
      const next = state.streamMode === "calib" ? "off" : "calib";
      if (next === "calib") { state.sensors.clear(); state.calPackets = 0; }
      post({ cmd: "set_stream", mode: next });
    };
    $("btn-cal-clear").onclick = () => $("cal-confirm").classList.remove("hidden");
    $("btn-cal-confirm-no").onclick = () => $("cal-confirm").classList.add("hidden");
    $("btn-cal-confirm-yes").onclick = () => { $("cal-confirm").classList.add("hidden"); state.sensors.clear(); post({ cmd: "reset", arg: 5 }); };

    // Profiles
    $("btn-prof-save").onclick = () => { const name = $("prof-name").value.trim(); if (!name) return; post({ cmd: "save_profile", name, dump: state.dump, macroNames: state.macroNames }); $("prof-name").value = ""; };
    $("btn-prof-import").onclick = () => post({ cmd: "import_profile" });
    $("btn-prof-folder").onclick = () => post({ cmd: "open_folder", which: "profiles" });
    $("btn-bkp-refresh").onclick = () => post({ cmd: "list_profiles" });
    $("btn-bkp-folder").onclick = () => post({ cmd: "open_folder", which: "backups" });

    // System
    $("poll-rates").querySelectorAll("button").forEach(b => b.onclick = () => { state.dump.settings[5] = +b.dataset.poll; state.dirty.settings = true; renderSystem(); updateSaveButtons(); });
    $("slider-sleep").oninput = e => { state.dump.settings[3] = +e.target.value; $("val-sleep").textContent = e.target.value == 0 ? (state.lang==="ru"?"Выкл":"Off") : `${e.target.value} ${state.lang==="ru"?"мин":"min"}`; state.dirty.settings = true; updateSaveButtons(); };
    $("slider-dz-top").oninput = e => { state.dump.settings[8] = +e.target.value; $("val-dz-top").textContent = `${(+e.target.value/100).toFixed(2)} ${t("unit")}`; state.dirty.settings = true; updateSaveButtons(); };
    $("slider-dz-bot").oninput = e => { state.dump.settings[9] = +e.target.value; $("val-dz-bot").textContent = `${(+e.target.value/100).toFixed(2)} ${t("unit")}`; state.dirty.settings = true; updateSaveButtons(); };
    $("chk-stab").onchange = e => { state.dump.settings[11] = e.target.checked ? 1 : 0; state.dirty.settings = true; updateSaveButtons(); };
    $("chk-adap").onchange = e => { state.dump.settings[14] = e.target.checked ? 1 : 0; state.dirty.settings = true; updateSaveButtons(); };
    $("chk-wake").onchange = e => { state.dump.settings[15] = e.target.checked ? 1 : 0; state.dirty.settings = true; updateSaveButtons(); };
    $("btn-save-settings").onclick = () => post({ cmd: "write_region", kind: "Settings", data: state.dump.settings, commit: true });

    document.querySelectorAll("[data-reset]").forEach(b => b.onclick = () => {
      state.pendingReset = +b.dataset.reset;
      $("reset-confirm-text").textContent = state.lang === "ru" ? `Сохранить бэкап и сбросить: ${b.textContent}?` : `Backup & reset: ${b.textContent}?`;
      $("reset-confirm").classList.remove("hidden");
    });
    $("btn-reset-no").onclick = () => $("reset-confirm").classList.add("hidden");
    $("btn-reset-yes").onclick = () => { $("reset-confirm").classList.add("hidden"); post({ cmd: "reset", arg: state.pendingReset }); };

    $("chk-autobkp").onchange = e => { state.cfg.auto_backup = e.target.checked; post({ cmd: "save_cfg", patch: { auto_backup: e.target.checked } }); };
    $("chk-tray").onchange = e => { state.cfg.close_to_tray = e.target.checked; post({ cmd: "save_cfg", patch: { close_to_tray: e.target.checked } }); };
    $("chk-autostart").onchange = e => { state.cfg.autostart = e.target.checked; post({ cmd: "set_autostart", enabled: e.target.checked }); };
    $("chk-autoupdate").onchange = e => { state.cfg.check_updates = e.target.checked; post({ cmd: "save_cfg", patch: { check_updates: e.target.checked } }); };
    $("btn-check-update").onclick = () => post({ cmd: "check_updates" });
    $("btn-top-update").onclick = () => { if (state.updateInfo) post({ cmd: "install_update" }); };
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
      const rep = `AK820 Control v${state.version}\nDevice: ${state.meta?.model_name} (${state.meta?.vid.toString(16)}:${state.meta?.pid.toString(16)})\nFW: v${info.fw}\nInfo: ${state.dump.info.slice(0,24).map(hex2).join(" ")}\n`;
      navigator.clipboard?.writeText(rep);
      showToast(state.lang === "ru" ? "Отчёт скопирован" : "Report copied");
    };
  }

  // Throttle heavy DOM updates during 0x64 calibration (15 FPS) so 82 keys never flicker wildly.
  let lastSensorPaint = 0;
  function flushSensorPaint() {
    state.calDirtyPaint = false;
    if (state.tab === "actuation") { renderMonitor(); renderBoardVisuals(); }
    else if (state.tab === "calibration") { renderCalibration(); renderBoardVisuals(); }
  }
  setInterval(() => {
    if (state.calDirtyPaint && performance.now() - lastSensorPaint >= 60) {
      lastSensorPaint = performance.now();
      flushSensorPaint();
    }
  }, 60);

  window.__ak820 = function (evt) {
    switch (evt.type) {
      case "init":
        state.lang = evt.lang || "ru";
        state.cfg = evt.cfg || state.cfg;
        state.colorOrder = (state.cfg.color_order || "rgb").toLowerCase();
        state.version = evt.version || state.version;
        state.macroNames = evt.macroNames || [];
        state.profiles = evt.profiles || [];
        state.backups = evt.backups || [];
        if (evt.tab) state.tab = evt.tab;
        applyTheme();
        renderAll();
        break;
      case "connected":
        state.connected = true;
        state.meta = evt.meta;
        state.dump = evt.dump;
        state.dump.colors = convertColorsFromWire(evt.dump.colors, state.colorOrder);
        state.limits = evt.limits || state.limits;
        state.macros = decodeMacrosFromDump(evt.dump.macros);
        if (!evt.meta.is_demo) {
          const led = evt.dump.led;
          if (!(led[1] === 255 && led[2] === 255 && led[3] === 255 && led[8] === 1)) {
            state.ledLocalColor = fromWire([led[1], led[2], led[3]], state.colorOrder);
            state.ledLocalRainbow = led[8] === 1;
          }
        }
        state.dirty = { rt:false, keys:false, fn:false, dks:false, macros:false, led:false, colors:false, settings:false };
        renderAll();
        ensureStreamForTab();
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
        // Restart live key travel monitoring after saving RT on the Actuation tab.
        if (evt.kind === "Rt" && state.tab === "actuation" && !state.simPausedByUser) {
          clearTimeout(state.resumeSimTimer);
          state.resumeSimTimer = setTimeout(() => ensureStreamForTab(), 150);
        }
        break;
      }
      case "stream_changed":
        state.streamMode = evt.mode;
        if (evt.mode === "off") {
          // Clear stale pressed visuals right away when stopping stream!
          state.calDirtyPaint = false;
        }
        renderAll();
        break;
      case "sensors": {
        state.calPackets += evt.batch.length;
        for (const s of evt.batch) {
          state.sensors.set(s.key_id, s);
          if (state.streamMode === "sim") state.liveKeyId = s.key_id;
        }
        if (state.streamMode === "sim") {
          if (state.tab === "actuation") { renderMonitor(); renderBoardVisuals(); }
        } else {
          state.calDirtyPaint = true;
        }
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
        if (evt.state === "checking") msg.textContent = state.lang === "ru" ? "Проверка…" : "Checking…";
        else if (evt.state === "up_to_date") { msg.textContent = state.lang === "ru" ? "Последняя версия" : "Up to date"; pill.classList.add("hidden"); bar.classList.add("hidden"); }
        else if (evt.state === "available") {
          state.updateInfo = evt.info;
          msg.textContent = `v${evt.info.version}`;
          pill.textContent = state.lang === "ru" ? `Обновить до v${evt.info.version}` : `Update v${evt.info.version}`;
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

  buildKeyboard();
  addThemeButton();
  wireControls();
  applyLocalization();

  if (!state.hasIpc) {
    const qp = new URLSearchParams(location.search);
    const demoDump = {
      info: [0,0,0,0x92,0x45,0x0C,0xB1,0x80,0x06,0x01,0,0,0x66,1,8,10,0x20,0x10,0,0,5,0,0,0,0,0,0,0,0,0,0,0],
      settings: [0,0,0,5,0,6,0,0,30,30,0,1,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0],
      keys: new Array(512).fill(0),
      led: [0x14,255,0,0,0xFF,0,0,0,0,5,3,0,0,0,0xAA,0x55],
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
      const rt = GROUPS.wasd.includes(k.id) ? 10 : 16;
      setU16(demoDump.rt, o+2, act); setU16(demoDump.rt, o+4, rt); setU16(demoDump.rt, o+6, rt);
      const co = k.id * 4;
      demoDump.colors[co] = k.id;
      if (GROUPS.wasd.includes(k.id)) { demoDump.colors[co+1]=37; demoDump.colors[co+2]=99; demoDump.colors[co+3]=235; }
    }
    const reqTab = qp.get("tab") || "actuation";
    window.__ak820({ type:"init", lang: qp.get("lang") || "ru", tab: reqTab, version:"0.5.0", cfg:{ auto_backup:true, close_to_tray:false, check_updates:true, autostart:false, color_order:"rgb" }, macroNames:["Copy (Ctrl+C)"], profiles:[{name:"CS2",created_at:"2026-12-27 22:00"}], backups:[{label:"initial_connect",created_at:"2026-12-27 21:55"}] });
    window.__ak820({ type:"connected", meta:{ model_name:"AJAZZ AK820 MAX HE", vid:0x0C45, pid:0x80B1, usb_manufacturer:"KEYBOARD", usb_product:"AK820MAX", has_bulk_ff67:true, is_demo:false }, dump:demoDump });
    if (reqTab === "actuation" || reqTab === "calibration") {
      state.streamMode = reqTab === "calibration" ? "calib" : "sim";
      const batch = KEYS.map(k => ({ key_id:k.id, calibrated: ![19,20,22,23,70,71].includes(k.id), rest_adc:2520, bottom_adc:1380, bottom_flag:true, live_adc: k.id===34?1910:2520, travel: k.id===34?184:0, stroke_dmm:34 }));
      window.__ak820({ type:"sensors", batch });
      state.liveKeyId = 34;
      flushSensorPaint();
    }
  } else {
    post({ cmd: "ready" });
  }
})();
