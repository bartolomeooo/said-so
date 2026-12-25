const update = byId("update");
const notice = byId("notice");
const retry = notice.querySelector("button");
const microphone = byId("microphone");
const time = byId("time");
const again = byId("again");
const record = byId("record");
const statusText = byId("status");
const shortcut = byId("shortcut");
const cancel = byId("cancel");
const copy = byId("copy");
const lessMotion = matchMedia("(prefers-reduced-motion: reduce)");
const MAC_KEYS = { Ctrl: "⌃", Alt: "⌥", Shift: "⇧", Super: "⌘" };

const app = {
  platform: "macos",
  animations: null,
  startedAt: 0,
  clock: 0,
  finishing: 0,
  keys: "",
  capturing: false,
  shortcutProblem: null,
  sound: null,
  copied: 0,
  offer: null,
};

const ask = (what, extra) => window.ipc.postMessage(JSON.stringify({ ask: what, with: extra }));

function knock(pitch, volume = 0.16) {
  app.sound ??= new AudioContext();
  app.sound.resume();
  const start = app.sound.currentTime;
  for (const [ratio, share, length] of [[1, 1, 0.11], [2.76, 0.35, 0.05], [5.4, 0.12, 0.025]]) {
    const tone = app.sound.createOscillator();
    const gain = app.sound.createGain();
    tone.frequency.setValueAtTime(pitch * ratio * 1.08, start);
    tone.frequency.exponentialRampToValueAtTime(pitch * ratio, start + 0.03);
    gain.gain.setValueAtTime(volume * share, start);
    gain.gain.exponentialRampToValueAtTime(0.0001, start + length);
    tone.connect(gain).connect(app.sound.destination);
    tone.start(start);
    tone.stop(start + length);
  }
  clearTimeout(knock.rest);
  knock.rest = setTimeout(() => app.sound.suspend(), 600);
}

function show(state) {
  view.state = state;
  main.dataset.state = state;
  const waiting = state === "idle" || state === "setup";
  clearInterval(app.clock);
  clearTimeout(app.finishing);
  notice.hidden = true;
  microphone.hidden = shortcut.hidden = !waiting;
  time.hidden = cancel.hidden = state !== "recording";
  record.hidden = !waiting && state !== "recording";
  record.disabled = state === "setup";
  record.setAttribute("aria-label", state === "recording" ? "Stop" : "Record");
  statusText.hidden = state !== "transcribing";
  statusText.textContent = state === "transcribing" ? "Transcribing" : "";
  again.hidden = copy.hidden = state !== "done";
  update.hidden = !waiting || !app.offer;
  textBox.contentEditable = state === "done" ? "plaintext-only" : "false";
  textBox.tabIndex = state === "done" ? 0 : -1;
  wake(state === "setup" ? 0 : 1.5);
}

function say(text, action = false) {
  notice.hidden = !text;
  notice.firstElementChild.textContent = text ?? "";
  retry.hidden = !action;
}

function startClock(passed) {
  app.startedAt = seconds() - passed;
  const tick = () => {
    const whole = Math.floor(seconds() - app.startedAt);
    time.textContent = `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
  };
  tick();
  app.clock = setInterval(tick, 250);
}

function finish(text, fresh) {
  textBox.textContent = text;
  textBox.scrollTop = 0;
  if (fresh) {
    knock(430, 0.1);
  }
  view.endedAt = seconds();
  if (fresh && view.animated && text) {
    burst();
  }
  show("done");
}

const written = () => textBox.innerText.replace(/\n$/, "");

const replies = {
  hello({ platform, animations }) {
    app.platform = platform;
    app.animations = animations;
    chooseMotion();
    showShortcut();
  },
  setup({ part, megabytes, problem }) {
    if (view.state !== "setup") {
      clearBars();
      show("setup");
    }
    view.part = part;
    const done = Math.round(part * megabytes);
    const step = part < 1 ? `Downloading the speech model, ${done} of ${megabytes} MB. This happens once.` : "Getting the speech model ready";
    say(problem ?? step, Boolean(problem));
    wake(0);
  },
  idle({ notice: text }) {
    clearBars();
    textBox.textContent = "";
    show("idle");
    say(text);
  },
  recording({ seconds: passed, fresh }) {
    settle();
    clearBars();
    if (fresh) {
      knock(340);
    }
    show("recording");
    startClock(passed);
  },
  sound({ frame }) {
    hear(frame);
  },
  transcribing({ seconds: length, fresh }) {
    if (fresh) {
      knock(220);
    } else {
      view.spokenBars = length * BARS_PER_SECOND * 0.7;
    }
    textBox.textContent = "";
    show("transcribing");
    fold();
  },
  done({ text, fresh }) {
    const left = view.animated && fresh ? FOLD_SECONDS - (seconds() - view.foldedAt) : 0;
    app.finishing = setTimeout(() => finish(text, fresh), Math.max(0, left * 1000));
  },
  microphones({ list, default: standard, chosen }) {
    const known = list.some((one) => one.id === chosen);
    const options = list.map(({ id, name }) => new Option(name, id, false, id === (known ? chosen : standard)));
    microphone.replaceChildren(...(options.length ? options : [new Option("No microphone", "")]));
    microphone.disabled = !options.length;
    fitMicrophone();
  },
  shortcut({ keys, problem }) {
    app.keys = keys;
    showShortcut();
    if (view.state === "idle" && (problem || app.shortcutProblem)) {
      say(problem);
    }
    app.shortcutProblem = problem;
  },
  update({ version, stage: step }) {
    app.offer = version;
    update.hidden = view.state !== "idle" && view.state !== "setup";
    update.disabled = step === "installing";
    update.textContent = { offered: `Update to ${version}`, installing: "Updating", failed: "Update failed, try again" }[step];
  },
};

function tell(message) {
  replies[message.tell]?.(message);
}

function fitMicrophone() {
  const name = microphone.selectedOptions[0]?.text ?? "";
  wave.font = getComputedStyle(microphone).font;
  microphone.style.width = `${Math.ceil(wave.measureText(name).width) + 38}px`;
}

function chooseMotion() {
  view.animated = app.animations ?? !lessMotion.matches;
  main.classList.toggle("calm", !view.animated);
  wake(0);
}

function showShortcut() {
  const names = app.keys.split("+").map((key) => key.replace(/^(Key|Digit|Arrow)/, ""));
  const mac = app.platform === "macos";
  shortcut.textContent = mac ? names.map((key) => MAC_KEYS[key] ?? ` ${key}`).join("") : names.join(" + ");
  shortcut.hidden = !app.keys || (view.state !== "idle" && view.state !== "setup");
}

function capture(on) {
  if (app.capturing === on) {
    return;
  }
  app.capturing = on;
  ask("capture", on);
  if (on) {
    shortcut.focus();
    shortcut.textContent = "Press new shortcut";
  } else {
    showShortcut();
  }
}

function captured(event) {
  event.preventDefault();
  if (event.key === "Escape") {
    return shortcut.blur();
  }
  if (["Control", "Alt", "Shift", "Meta", "AltGraph"].includes(event.key) || event.repeat) {
    return;
  }
  const held = [["ctrlKey", "Ctrl"], ["altKey", "Alt"], ["shiftKey", "Shift"], ["metaKey", "Super"]];
  const keys = [...held.filter(([flag]) => event[flag]).map(([, name]) => name), event.code].join("+");
  app.capturing = false;
  shortcut.blur();
  ask("shortcut", keys);
}

function copyAll() {
  const text = written();
  const put = (event) => {
    event.clipboardData.setData("text/plain", text);
    event.preventDefault();
    event.stopImmediatePropagation();
  };
  addEventListener("copy", put, { capture: true, once: true });
  const range = document.createRange();
  range.selectNodeContents(textBox);
  getSelection().removeAllRanges();
  getSelection().addRange(range);
  const worked = document.execCommand("copy");
  getSelection().removeAllRanges();
  removeEventListener("copy", put, { capture: true });
  if (worked) {
    knock(520, 0.07);
  }
  copy.lastElementChild.textContent = worked ? "Copied" : "Copy failed";
  clearTimeout(app.copied);
  app.copied = setTimeout(() => (copy.lastElementChild.textContent = "Copy all"), 1600);
}

record.onclick = () => ask(view.state === "recording" ? "stop" : "record");
again.onclick = () => ask("record");
cancel.onclick = () => ask("cancel");
retry.onclick = () => ask("download");
update.onclick = () => ask("update");
copy.onclick = copyAll;
microphone.onchange = () => {
  fitMicrophone();
  ask("microphone", microphone.value || null);
};
shortcut.onclick = () => capture(true);
shortcut.onblur = () => capture(false);
textBox.oninput = () => ask("edit", written());
document.querySelector("header").onmousedown = (event) => {
  if (event.button === 0 && event.target.tagName !== "BUTTON") {
    ask("drag");
  }
};

addEventListener("copy", (event) => {
  event.clipboardData.setData("text/plain", getSelection().toString());
  event.preventDefault();
});
addEventListener("keydown", (event) => {
  if (app.capturing) {
    captured(event);
  } else if (event.key === "Escape" && view.state === "recording") {
    ask("cancel");
  }
});
addEventListener("contextmenu", (event) => {
  if (!textBox.contains(event.target)) {
    event.preventDefault();
  }
});
for (const kind of ["dragover", "drop"]) {
  addEventListener(kind, (event) => event.preventDefault());
}
darkMode.onchange = () => wake(0);
lessMotion.onchange = chooseMotion;
new ResizeObserver(resize).observe(stage);
ask("ready");
