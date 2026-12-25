const BARS_PER_SECOND = 18;
const STEP = 7;
const BAR = 3.5;
const KEPT_BARS = 256;
const BANDS = 10;
const FLOW = 160;
const FLOW_RATE = 60;
const FLOW_SPEED = 430;
const LINE = 29;
const FOLD_SECONDS = 1.25;
const GLOW = 96;
const COLORS = {
  light: { wave: "rgb(36,64,216)", dot: "rgb(222,217,208)", grain: [120, 84, 40, 0.26], glow: [36, 64, 216, 0.2] },
  dark: { wave: "rgb(143,162,255)", dot: "rgb(62,58,54)", grain: [243, 223, 187, 0.15], glow: [143, 162, 255, 0.34] },
};

const byId = (id) => document.getElementById(id);
const main = document.querySelector("main");
const stage = document.querySelector(".stage");
const footer = document.querySelector("footer");
const textBox = byId("text");
const waveCanvas = byId("wave");
const fieldCanvas = byId("field");
const wave = waveCanvas.getContext("2d");
const field = fieldCanvas.getContext("2d");
const darkMode = matchMedia("(prefers-color-scheme: dark)");

const lows = new Float32Array(KEPT_BARS);
const highs = new Float32Array(KEPT_BARS);
const bands = new Float32Array(BANDS);
const heardBands = new Float32Array(BANDS).fill(-120);
const loudest = new Float32Array(BANDS).fill(-48);
const flow = new Float32Array(FLOW * BANDS);

const view = {
  state: "idle",
  part: 0,
  animated: true,
  width: 0,
  height: 0,
  mainWidth: 0,
  mainHeight: 0,
  buttonX: 0,
  buttonY: 0,
  fieldTop: 0,
  reach: 0,
  wide: 1,
  head: 0,
  scroll: 0,
  incoming: [],
  top: -12,
  talking: false,
  spokenBars: 0,
  level: 0,
  voice: 0,
  calm: 1,
  flowHead: 0,
  flowTime: 0,
  grain: [],
  words: [],
  pieces: [],
  foldedAt: 0,
  burstAt: 0,
  endedAt: 0,
  lastFrame: 0,
  awakeUntil: 0,
  running: false,
};

const seconds = () => performance.now() / 1000;
const mix = (a, b, part) => a + (b - a) * part;
const clamp = (x) => Math.min(1, Math.max(0, x));
const ease = (x) => (x < 0.5 ? 4 * x ** 3 : 1 - (2 - 2 * x) ** 3 / 2);
const decibels = (x) => 20 * Math.log10(Math.abs(x) + 1e-6);
const tall = (x) => clamp((decibels(x) - view.top - 2) / 40 + 1) ** 2;
const recent = (bars, age) => bars[(view.head - age + KEPT_BARS) % KEPT_BARS];
const colors = () => (darkMode.matches ? COLORS.dark : COLORS.light);

function resize() {
  const scale = devicePixelRatio || 1;
  const stageArea = stage.getBoundingClientRect();
  const mainArea = main.getBoundingClientRect();
  const footerArea = footer.getBoundingClientRect();
  view.width = stageArea.width;
  view.height = stageArea.height;
  view.mainWidth = mainArea.width;
  view.mainHeight = mainArea.height;
  view.buttonX = mainArea.width / 2;
  view.buttonY = footerArea.top + footerArea.height / 2 - mainArea.top;
  view.reach = Math.max(1, view.buttonY - stage.offsetTop - view.height / 2 - 40);
  view.wide = (view.mainWidth * 0.56) / view.reach;
  view.fieldTop = Math.floor(view.buttonY - Math.max(view.reach, GLOW));
  waveCanvas.width = view.width * scale;
  waveCanvas.height = view.height * scale;
  wave.setTransform(scale, 0, 0, scale, 0, 0);
  fieldCanvas.style.top = `${view.fieldTop}px`;
  fieldCanvas.style.height = `${view.mainHeight - view.fieldTop}px`;
  fieldCanvas.width = view.mainWidth * scale;
  fieldCanvas.height = (view.mainHeight - view.fieldTop) * scale;
  field.setTransform(scale, 0, 0, scale, 0, -view.fieldTop * scale);
  drawGrainPlan();
  if (view.state === "transcribing") {
    view.pieces = spread(imaginedWords());
  }
  wake(0);
}

function drawGrainPlan() {
  view.grain = [];
  const edge = view.reach + 12;
  let radius = 40;
  for (let ring = 0; radius < edge * 1.6; ring++) {
    const line = [];
    const steps = Math.ceil((radius * 6.3) / 8);
    for (let i = 0; i <= steps; i++) {
      const angle = (i / steps) * Math.PI * 2;
      const wobble = 0.05 * Math.sin(angle * 2 + 0.8 + radius / 210) + 0.04 * Math.sin(angle * 3 - 1.1 - radius / 150);
      const x = view.buttonX + Math.cos(angle) * radius * (1 + wobble) * 1.5;
      const y = view.buttonY + Math.sin(angle) * radius * (1 + wobble);
      const far = Math.hypot(x - view.buttonX, y - view.buttonY) || 1;
      const side = Math.abs(Math.atan2(x - view.buttonX, view.buttonY - y)) / Math.PI;
      line.push({
        x,
        y,
        awayX: (x - view.buttonX) / far,
        awayY: (y - view.buttonY) / far,
        late: (far / FLOW_SPEED) * FLOW_RATE,
        band: Math.min(BANDS - 1.01, (side / 0.5) * (BANDS - 1)),
        strength: Math.exp(-far / 500) * 9,
        outside: y > view.mainHeight + 12 || Math.hypot((x - view.buttonX) / view.wide, y - view.buttonY) > edge,
      });
    }
    view.grain.push(line);
    radius += 14 + 3 * Math.sin(ring * 1.7);
  }
}

function hear(frame) {
  view.incoming.push(...frame.bars);
  heardBands.set(frame.bands);
}

function addBar([low, high]) {
  const peak = decibels(Math.max(-low, high));
  view.talking = peak > Math.max(-42, view.top - 26);
  if (peak > view.top) {
    view.top = mix(view.top, peak, 0.5);
  } else if (view.talking) {
    view.top = Math.max(-30, view.top - 1.5 / BARS_PER_SECOND);
  }
  view.spokenBars += view.talking ? 1 : 0;
  view.head = (view.head + 1) % KEPT_BARS;
  lows[view.head] = tall(low);
  highs[view.head] = tall(high);
}

function scrollBars(passed) {
  const barTime = 1 / BARS_PER_SECOND;
  view.scroll += passed * (view.incoming.length > 4 ? 1.25 : 1);
  while (view.scroll >= barTime && view.incoming.length) {
    view.scroll -= barTime;
    addBar(view.incoming.shift());
  }
  view.scroll = Math.min(view.scroll, barTime);
}

function followVoice(passed, listening) {
  const bursting = view.burstAt && seconds() - view.burstAt < 0.1;
  for (let band = 0; band < BANDS; band++) {
    let value = 0;
    if (listening) {
      const loudness = heardBands[band];
      loudest[band] = Math.max(loudness, loudest[band] - (view.talking ? 2.5 * passed : 0), -82);
      value = clamp((loudness - loudest[band]) / 30 + 1) ** 1.7 * view.voice;
    }
    bands[band] += ((bursting ? 1 : value) - bands[band]) * Math.min(1, passed * 24);
  }
  for (view.flowTime += passed; view.flowTime >= 1 / FLOW_RATE; view.flowTime -= 1 / FLOW_RATE) {
    view.flowHead = (view.flowHead + 1) % FLOW;
    flow.set(bands, view.flowHead * BANDS);
  }
}

function push(point) {
  const age = Math.floor(point.late);
  const band = Math.floor(point.band);
  const newer = ((view.flowHead - age + FLOW * 2) % FLOW) * BANDS + band;
  const older = ((view.flowHead - age - 1 + FLOW * 2) % FLOW) * BANDS + band;
  const between = point.band - band;
  const now = mix(flow[newer], flow[newer + 1], between);
  const before = mix(flow[older], flow[older + 1], between);
  return mix(now, before, point.late - age) * point.strength;
}

function drawField(passed) {
  const { grain, glow } = colors();
  view.calm += ((view.state === "done" ? 0.5 : 1) - view.calm) * Math.min(1, passed * 5);
  field.clearRect(0, view.fieldTop, view.mainWidth, view.mainHeight);
  field.lineJoin = "round";
  field.lineWidth = 1;
  field.beginPath();
  for (const line of view.grain) {
    let drawing = false;
    for (const point of line) {
      if (point.outside) {
        drawing = false;
        continue;
      }
      const moved = view.animated ? push(point) : 0;
      const x = point.x + point.awayX * moved;
      const y = point.y + point.awayY * moved;
      drawing ? field.lineTo(x, y) : field.moveTo(x, y);
      drawing = true;
    }
  }
  field.strokeStyle = `rgba(${grain.slice(0, 3)},${grain[3] * view.calm})`;
  field.stroke();
  fadeGrain();
  const strength = view.voice * (0.35 + 0.65 * view.level) * glow[3];
  if (strength > 0.004) {
    field.fillStyle = radial(view.buttonX, view.buttonY, 20, GLOW, [[0, 1], [0.3, 0.55], [0.6, 0.18], [1, 0]], glow.slice(0, 3), strength);
    field.fillRect(view.buttonX - GLOW, view.buttonY - GLOW, GLOW * 2, GLOW * 2);
  }
}

function fadeGrain() {
  const { reach, wide } = view;
  field.save();
  field.globalCompositeOperation = "destination-in";
  field.translate(view.buttonX, view.buttonY);
  field.scale(wide, 1);
  field.fillStyle = radial(0, 0, 0, reach, [[0, 1], [0.35, 0.85], [0.7, 0.35], [1, 0]], [0, 0, 0], 1);
  field.fillRect(-view.buttonX / wide, view.fieldTop - view.buttonY, view.mainWidth / wide, view.mainHeight);
  field.restore();
}

function radial(x, y, inner, outer, stops, color, strength) {
  const gradient = field.createRadialGradient(x, y, inner, x, y, outer);
  for (const [at, value] of stops) {
    gradient.addColorStop(at, `rgba(${color},${value * strength})`);
  }
  return gradient;
}

function column(age) {
  const up = recent(highs, age) * view.height * 0.36;
  const down = recent(lows, age) * view.height * 0.36;
  return {
    x: view.width + STEP - (age + view.scroll * BARS_PER_SECOND) * STEP,
    y: view.height / 2 - up - BAR / 2,
    height: up + down + BAR,
    loud: up + down > 1,
  };
}

function columns() {
  const count = Math.ceil(view.width / STEP) + 2;
  return Array.from({ length: Math.min(count, KEPT_BARS) }, (_, i) => column(count - 1 - i));
}

function pill(path, x, y, width, height) {
  path.roundRect(x, y, width, height, Math.min(width, height) / 2);
}

function fill(path, color, alpha = 1) {
  wave.globalAlpha = alpha;
  wave.fillStyle = color;
  wave.fill(path);
  wave.globalAlpha = 1;
}

function imaginedWords() {
  const style = getComputedStyle(textBox);
  const left = parseFloat(style.paddingLeft);
  const right = view.width - parseFloat(style.paddingRight);
  const count = Math.max(4, Math.round((view.spokenBars / BARS_PER_SECOND) * 2.4));
  const words = [];
  let x = left;
  let y = parseFloat(style.paddingTop) + LINE / 2;
  for (let i = 0; i < count; i++) {
    const width = 26 + 66 * Math.abs(Math.sin(i * 2.1 + 0.6) * Math.cos(i * 0.7));
    if (x + width > right) {
      x = left;
      y += LINE;
    }
    if (y > view.height) {
      break;
    }
    words.push({ x, y, width });
    x += width + 5;
  }
  return words;
}

function writtenWords() {
  const area = stage.getBoundingClientRect();
  const node = textBox.firstChild;
  const range = document.createRange();
  const words = [];
  for (const match of node.data.matchAll(/\S+/g)) {
    range.setStart(node, match.index);
    range.setEnd(node, match.index + match[0].length);
    const place = range.getBoundingClientRect();
    const y = place.top + place.height / 2 - area.top;
    if (y >= view.height) {
      break;
    }
    words.push({ x: place.left - area.left, y, width: place.width });
  }
  return words;
}

function spread(words) {
  const all = columns();
  const said = all.some((bar) => bar.loud) ? all.filter((bar) => bar.loud) : all;
  const peak = Math.max(40, ...said.map((bar) => bar.height));
  const counts = words.map((word) => Math.max(1, Math.round(word.width / 4.8)));
  const total = counts.reduce((sum, count) => sum + count, 0);
  let index = 0;
  return words.flatMap((word, i) =>
    Array.from({ length: counts[i] }, (_, step) => {
      const part = (index * said.length) / total;
      const bar = said[Math.floor(part)];
      const rough = 0.62 + 0.38 * Math.sin(index * 2.4) * Math.sin(index * 0.83 + 1);
      const arch = 0.5 + 0.5 * Math.sin((Math.PI * (step + 0.5)) / counts[i]);
      index++;
      return {
        bar,
        x: word.x + ((step + 0.5) * word.width) / counts[i],
        y: word.y,
        height: Math.max(3, ((20 * bar.height) / peak) * rough * arch),
        wait: 0.42 * clamp(bar.x / view.width) + (part % 1) * 0.1,
      };
    }),
  );
}

function fold() {
  view.pieces = spread(imaginedWords());
  view.foldedAt = seconds();
}

function burst() {
  const before = view.pieces;
  view.words = writtenWords();
  view.pieces = spread(view.words).map((piece, i, all) => {
    const from = before[Math.floor((i * before.length) / all.length)] ?? piece;
    return { ...piece, fromX: from.x, fromY: from.y, fromHeight: from.height };
  });
  view.burstAt = seconds();
  landWords();
}

function landWords() {
  let index = 0;
  const parts = textBox.textContent.split(/(\s+)/);
  const nodes = [];
  while (parts.length && index < view.words.length) {
    const part = parts.shift();
    if (!/\S/.test(part)) {
      nodes.push(part);
      continue;
    }
    const word = view.words[index++];
    const x = word.x + word.width / 2 - view.buttonX;
    const far = Math.max(0, Math.hypot(x, word.y + stage.offsetTop - view.buttonY) - 30);
    const span = document.createElement("span");
    span.className = "word";
    span.textContent = part;
    span.style.animationDelay = `${((Math.sqrt(184900 + 1040 * far) - 430) / 520).toFixed(3)}s`;
    nodes.push(span);
  }
  textBox.replaceChildren(...nodes, parts.join(""));
}

function settle() {
  view.burstAt = 0;
  for (const word of textBox.querySelectorAll(".word")) {
    word.replaceWith(...word.childNodes);
  }
  textBox.normalize();
}

function drawBars() {
  const { wave: ink, dot } = colors();
  const listening = view.state === "recording";
  const filled = view.state === "setup" ? view.part * view.width : 0;
  const inked = new Path2D();
  const dots = new Path2D();
  for (const bar of columns()) {
    const colored = (listening && bar.loud) || bar.x < filled;
    pill(colored ? inked : dots, bar.x, bar.y, BAR, bar.height);
  }
  fill(dots, dot);
  fill(inked, ink);
}

function drawPieces(now) {
  const { wave: ink, dot } = colors();
  const folding = now - view.foldedAt;
  const bursting = view.burstAt ? now - view.burstAt : 0;
  const front = view.burstAt ? 30 + 430 * bursting + 260 * bursting * bursting : 0;
  const centerY = view.buttonY - stage.offsetTop;
  if (view.state === "transcribing" && folding < 0.25) {
    const dots = new Path2D();
    columns().filter((bar) => !bar.loud).forEach((bar) => pill(dots, bar.x, bar.y, BAR, bar.height));
    fill(dots, dot, 1 - folding / 0.25);
  }
  const together = new Path2D();
  for (const piece of view.pieces) {
    const time = view.burstAt ? 1 : clamp((folding - piece.wait) / 0.66);
    const moved = view.animated ? ease(clamp((time - 0.2) / 0.8)) : 1;
    const shrunk = view.animated ? 1 - (1 - clamp(time / 0.42)) ** 3 : 1;
    let x = mix(piece.bar.x + BAR / 2, piece.x, moved);
    let y = mix(piece.bar.y + piece.bar.height / 2, piece.y, moved);
    let height = mix(piece.bar.height, piece.height, shrunk);
    let left = 1;
    if (view.burstAt) {
      const arranged = ease(clamp(bursting / 0.4));
      x = mix(piece.fromX, piece.x, arranged);
      y = mix(piece.fromY, piece.y, arranged);
      height = mix(piece.fromHeight, piece.height, arranged);
    }
    if (view.animated) {
      height *= mix(1, 0.72 + 0.5 * (0.5 + 0.5 * Math.sin(now * 7.5 - piece.x * 0.045 - piece.y * 0.05)), moved);
    }
    if (view.burstAt) {
      const far = Math.hypot(x - view.buttonX, y - centerY) || 1;
      const gap = front - far;
      left = 1 - clamp(gap / 24);
      if (!left) {
        continue;
      }
      const bump = gap > 0 ? 1 : Math.exp(-((gap / 48) ** 2));
      height *= 1 + 1.1 * bump;
      x += ((x - view.buttonX) / far) * bump * 6;
      y += ((y - centerY) / far) * bump * 6;
    }
    const width = mix(BAR, 2.4, moved);
    const path = left < 1 ? new Path2D() : together;
    pill(path, x - width / 2, y - height / 2, width, height);
    if (left < 1) {
      fill(path, ink, left);
    }
  }
  fill(together, ink, view.animated ? 1 : clamp(folding / 0.4));
}

function drawFading(now) {
  const left = 1 - (now - view.endedAt) / 0.3;
  if (left <= 0) {
    return;
  }
  const path = new Path2D();
  view.pieces.forEach((piece) => pill(path, piece.x - 1.2, piece.y - piece.height / 2, 2.4, piece.height));
  fill(path, colors().wave, left);
}

function draw() {
  const now = seconds();
  const passed = Math.min(0.25, now - view.lastFrame);
  const listening = view.state === "recording";
  view.lastFrame = now;
  if (listening) {
    scrollBars(passed);
  }
  const heard = listening ? (recent(highs, 0) + recent(lows, 0)) / 2 : 0;
  const speaking = listening && view.talking;
  view.level += (heard - view.level) * Math.min(1, passed * 12);
  view.voice += ((speaking ? 1 : 0) - view.voice) * Math.min(1, passed * (speaking ? 16 : listening ? 3.4 : 9));
  followVoice(passed, listening);
  wave.clearRect(0, 0, view.width, view.height);
  if (view.state === "transcribing" || view.burstAt) {
    drawPieces(now);
  } else if (view.state !== "done") {
    drawBars();
  } else if (!view.animated) {
    drawFading(now);
  }
  if (view.burstAt && now - view.burstAt > 1.6) {
    settle();
  }
  drawField(passed);
  const busy = listening || view.state === "transcribing" || view.burstAt || now < view.awakeUntil;
  view.running = Boolean(busy);
  if (busy) {
    requestAnimationFrame(draw);
  }
}

function wake(forSeconds) {
  view.awakeUntil = Math.max(view.awakeUntil, seconds() + forSeconds);
  if (!view.running) {
    view.running = true;
    view.lastFrame = seconds();
    requestAnimationFrame(draw);
  }
}

function clearBars() {
  lows.fill(0);
  highs.fill(0);
  Object.assign(view, { scroll: 0, incoming: [], talking: false, spokenBars: 0, level: 0, voice: 0, pieces: [], words: [] });
}
