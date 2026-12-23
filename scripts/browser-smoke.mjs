// Cross-browser smoke test for NOHALF BENCH ui/index.html (Playwright: Chromium, Firefox, WebKit).
// Runs on GitHub Actions ubuntu-latest from .github/workflows/check.yml (job: browser-smoke).
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { chromium, firefox, webkit } from 'playwright';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '..');
const pageUrl = pathToFileURL(path.join(repoRoot, 'ui', 'index.html')).href;

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let failures = 0;
let total = 0;
function check(engine, name, cond, detail) {
  total++;
  if (!cond) { failures++; console.log(`FAIL  [${engine}] ${name} :: ${detail === undefined ? '' : detail}`); }
  else console.log(`PASS  [${engine}] ${name}`);
}

async function runEngine(label, type) {
  const browser = await type.launch({ headless: true });
  const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1 });
  const page = await context.newPage();
  const pageErrors = [];
  const consoleErrors = [];
  page.on('pageerror', (e) => pageErrors.push(String(e && e.stack ? e.stack : e)));
  page.on('console', (m) => { if (m.type() === 'error') consoleErrors.push(m.text()); });

  await page.goto(pageUrl);
  await sleep(400);

  check(label, 'loads without page errors', pageErrors.length === 0, pageErrors.join(' | '));
  check(label, 'default Korean stage title', (await page.textContent('#stageTitle')) === '측정할 모델을 불러오세요', await page.textContent('#stageTitle'));
  check(label, 'html lang=ko', (await page.evaluate(() => document.documentElement.lang)) === 'ko');

  // browser capability probe (reported honestly; WebCrypto availability depends on the file:// origin)
  const caps = await page.evaluate(() => {
    let ls = true;
    try { localStorage.setItem('__nohalf_probe', '1'); localStorage.removeItem('__nohalf_probe'); } catch (e) { ls = String(e && e.name); }
    return {
      webcrypto: !!(window.crypto && window.crypto.subtle && typeof window.crypto.subtle.digest === 'function'),
      localStorage: ls,
      clipboard: !!(navigator.clipboard && navigator.clipboard.writeText),
      dirPicker: typeof window.showDirectoryPicker === 'function',
      resizeObserver: typeof ResizeObserver === 'function',
      colorMix: typeof CSS !== 'undefined' && typeof CSS.supports === 'function' ? CSS.supports('background', 'color-mix(in srgb, #fff 90%, transparent)') : null
    };
  });
  console.log(`CAPS  [${label}] ${JSON.stringify(caps)}`);
  // localStorage may be blocked on file:// in some WebKit builds; the UI guards every access, so booting is what matters.
  check(label, 'boots with or without localStorage', caps.localStorage === true || (await page.textContent('#stageTitle')) === '측정할 모델을 불러오세요', String(caps.localStorage));

  // workspace via the stage link
  await page.click('#btnStageViewBaselines');
  await sleep(400);
  const wsVisible = await page.evaluate(() => !document.getElementById('workspaceView').classList.contains('is-hidden'));
  check(label, 'workspace opens from stage link', wsVisible);
  const rows = await page.locator('#benchTbody tr').count();
  check(label, 'recommended rows rendered (>= 8)', rows >= 8, rows);
  const canvasW = await page.evaluate(() => document.getElementById('benchCanvas').width);
  check(label, 'benchCanvas has a raster backing store', canvasW > 100, canvasW);
  check(label, 'table contains Claude Opus 5.6 (Max)', (await page.textContent('#benchTbody')).includes('Claude Opus 5.6 (Max)'));

  await page.click('#btnBackToImport');
  await sleep(300);
  check(label, 'stage returns via back button', await page.evaluate(() => document.getElementById('emptyStageView').classList.contains('show')));

  // language switch to Japanese through the settings modal
  await page.click('#btnOpenSettings');
  await page.waitForSelector('#settingsModal.open', { timeout: 5000 });
  await page.click('#tabEnv');
  await page.click('#modalLangPicker .picker-trigger');
  await page.waitForSelector('#modalLangList .picker-item[data-code="ja"]', { state: 'visible', timeout: 5000 });
  await page.click('#modalLangList .picker-item[data-code="ja"]');
  await sleep(250);
  check(label, 'ja stage title applied', (await page.textContent('#stageTitle')) === '測定するモデルを読み込んでください', await page.textContent('#stageTitle'));
  check(label, 'html lang=ja', (await page.evaluate(() => document.documentElement.lang)) === 'ja');
  check(label, 'ja placeholder applied', (await page.getAttribute('#inpStageEndpoint', 'placeholder')).includes('OpenAI 互換'), await page.getAttribute('#inpStageEndpoint', 'placeholder'));
  await page.click('#btnCloseSettings');
  await sleep(200);

  check(label, 'no page errors after flow', pageErrors.length === 0, pageErrors.join(' | '));
  check(label, 'no console errors after flow', consoleErrors.length === 0, consoleErrors.join(' | '));

  await browser.close();
}

// Mobile viewport (375x812, Spanish): the top bar must wrap to two rows and grow its height
// instead of clipping controls outside a fixed 50px header.
async function runMobile(label, type) {
  const browser = await type.launch({ headless: true });
  const context = await browser.newContext({ viewport: { width: 375, height: 812 }, deviceScaleFactor: 1 });
  const page = await context.newPage();
  const pageErrors = [];
  page.on('pageerror', (e) => pageErrors.push(String(e && e.stack ? e.stack : e)));

  await page.goto(pageUrl);
  await sleep(400);
  await page.click('#btnOpenSettings');
  await page.waitForSelector('#settingsModal.open', { timeout: 5000 });
  await page.click('#tabEnv');
  await page.click('#modalLangPicker .picker-trigger');
  await page.waitForSelector('#modalLangList .picker-item[data-code="es"]', { state: 'visible', timeout: 5000 });
  await page.click('#modalLangList .picker-item[data-code="es"]');
  await sleep(250);
  await page.click('#btnCloseSettings');
  await sleep(250);
  check(`${label}/375x812`, 'es language applied', (await page.evaluate(() => document.documentElement.lang)) === 'es');

  // open the workspace so the full top bar (Simple / Editar / Ajustes / Exportar PNG) is visible
  await page.click('#btnStageViewBaselines');
  await sleep(400);

  const m = await page.evaluate(() => {
    const bar = document.querySelector('.topbar');
    const inner = document.querySelector('.topbar-inner');
    const br = bar.getBoundingClientRect();
    const ir = inner.getBoundingClientRect();
    const controls = [...inner.querySelectorAll('button, .seg, .picker-trigger')].filter(el => {
      const r = el.getBoundingClientRect();
      return r.width > 0 && r.height > 0;
    });
    const maxBottom = Math.max(ir.bottom, ...controls.map(el => el.getBoundingClientRect().bottom));
    const maxRight = Math.max(ir.right, ...controls.map(el => el.getBoundingClientRect().right));
    return {
      barHeight: +br.height.toFixed(1),
      innerHeight: +ir.height.toFixed(1),
      overflowBottom: +(maxBottom - br.bottom).toFixed(1),
      overflowRight: +(maxRight - window.innerWidth).toFixed(1),
      scrollWidth: document.documentElement.scrollWidth,
      innerWidth: window.innerWidth
    };
  });
  console.log(`MOBILE [${label}] ${JSON.stringify(m)}`);
  check(`${label}/375x812`, 'topbar grows to fit wrapped rows (height:auto, not fixed 50px)', m.barHeight >= m.innerHeight - 0.5 && m.barHeight >= 50, `${m.barHeight} vs inner ${m.innerHeight}`);
  check(`${label}/375x812`, 'no topbar control protrudes below the header', m.overflowBottom <= 1, m.overflowBottom);
  check(`${label}/375x812`, 'no topbar control protrudes past the right edge', m.overflowRight <= 1, m.overflowRight);
  check(`${label}/375x812`, 'no horizontal page overflow at 375px (es)', m.scrollWidth <= m.innerWidth + 1, `${m.scrollWidth} > ${m.innerWidth}`);
  check(`${label}/375x812`, 'no page errors on mobile (es)', pageErrors.length === 0, pageErrors.join(' | '));
  await browser.close();
}

(async () => {
  for (const [label, type] of [['chromium', chromium], ['firefox', firefox], ['webkit', webkit]]) {
    try {
      await runEngine(label, type);
    } catch (e) {
      total++; failures++;
      console.log(`FAIL  [${label}] engine run crashed :: ${e && e.stack ? e.stack : e}`);
    }
    try {
      await runMobile(label, type);
    } catch (e) {
      total++; failures++;
      console.log(`FAIL  [${label}/375x812] mobile run crashed :: ${e && e.stack ? e.stack : e}`);
    }
  }
  console.log(`\nSUMMARY PASS ${total - failures} / ${total}, FAIL ${failures}`);
  process.exit(failures ? 1 : 0);
})();
