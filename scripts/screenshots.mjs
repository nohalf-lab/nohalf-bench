// Real-browser screenshot + demo GIF capture for NOHALF BENCH.
// Runs on GitHub Actions ubuntu-latest (Playwright headless Chromium + ffmpeg).
// Every file written to docs/assets/ is produced by an actual browser rendering ui/index.html — no synthetic images.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { chromium } from 'playwright';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(__dirname, '..');
const htmlPath = path.join(repoRoot, 'ui', 'index.html');
const pageUrl = pathToFileURL(htmlPath).href;
const assetsDir = path.join(repoRoot, 'docs', 'assets');
const tmpDir = path.join(repoRoot, '.screenshot-tmp');

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function setLang(page, code) {
  await page.click('#btnOpenSettings');
  await page.waitForSelector('#settingsModal.open', { timeout: 5000 });
  await page.click('#tabEnv');
  await page.click('#modalLangPicker .picker-trigger');
  const item = `#modalLangList .picker-item[data-code="${code}"]`;
  await page.waitForSelector(item, { state: 'visible', timeout: 5000 });
  await page.click(item);
  await sleep(180);
  await page.click('#btnCloseSettings');
  await sleep(200);
}

function sha256(file) {
  return crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
}

async function captureStills(browser) {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 });
  const page = await context.newPage();
  const pageErrors = [];
  const consoleErrors = [];
  page.on('pageerror', (e) => pageErrors.push(String(e && e.stack ? e.stack : e)));
  page.on('console', (m) => { if (m.type() === 'error') consoleErrors.push(m.text()); });

  const files = [];
  async function shot(name, opts = {}) {
    const file = path.join(assetsDir, name);
    await page.screenshot({ path: file, fullPage: !!opts.fullPage });
    const st = fs.statSync(file);
    if (st.size < 12000) throw new Error(`screenshot too small (${st.size} bytes): ${name}`);
    files.push({ name: `docs/assets/${name}`, bytes: st.size, sha256: sha256(file) });
    console.log(`captured docs/assets/${name} (${st.size} bytes)`);
  }

  await page.goto(pageUrl);
  await page.evaluate(() => (document.fonts && document.fonts.ready ? document.fonts.ready.catch(() => {}) : Promise.resolve()));
  await sleep(500);

  // 01 — stage screen: Korean (default) and English
  if ((await page.textContent('#stageTitle')) !== '측정할 모델을 불러오세요') {
    throw new Error('unexpected default stage title: ' + (await page.textContent('#stageTitle')));
  }
  await shot('01-stage-ko.png');
  await setLang(page, 'en');
  if ((await page.textContent('#stageTitle')) !== 'Import a model to benchmark') {
    throw new Error('unexpected English stage title: ' + (await page.textContent('#stageTitle')));
  }
  await shot('01-stage-en.png');

  // enter the 34-model baseline workspace and show all 34 models
  await page.click('#btnStageViewBaselines');
  await sleep(400);
  await page.click('#presetStrip .preset-chip[data-preset="all_34"]');
  await sleep(400);
  const rows34 = await page.locator('#benchTbody tr').count();
  if (rows34 !== 34) throw new Error('expected 34 catalog rows, got ' + rows34);

  // 02 — scatter (value) view
  await page.click('#viewTabs .seg-btn[data-view="scatter"]');
  await sleep(400);
  await shot('02-baselines-scatter.png');

  // 03 — bar view
  await page.click('#viewTabs .seg-btn[data-view="bar"]');
  await sleep(400);
  await shot('03-baselines-bar.png');

  // 04 — rank view (full page so all 34 ranked rows are visible)
  await page.click('#viewTabs .seg-btn[data-view="rank"]');
  await sleep(400);
  await shot('04-baselines-rank.png', { fullPage: true });

  // 05 — Verify Receipt Hash dialog (Korean UI)
  await setLang(page, 'ko');
  await page.click('#btnOpenSide');
  await sleep(250);
  await page.click('#sideVerify');
  await page.waitForSelector('#verifyModal.open', { timeout: 5000 });
  await sleep(350);
  await shot('05-verify-modal.png');
  await page.click('#btnVerifyDone');
  await sleep(200);

  const canvas = await page.evaluate(() => {
    const c = document.getElementById('benchCanvas');
    return c ? { width: c.width, height: c.height } : null;
  });

  await context.close();
  if (pageErrors.length) throw new Error('page errors: ' + pageErrors.join(' | '));
  if (consoleErrors.length) throw new Error('console errors: ' + consoleErrors.join(' | '));
  return { files, canvas };
}

async function captureDemoGif(browser) {
  fs.rmSync(tmpDir, { recursive: true, force: true });
  fs.mkdirSync(tmpDir, { recursive: true });
  const context = await browser.newContext({
    viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1,
    recordVideo: { dir: tmpDir, size: { width: 1280, height: 720 } }
  });
  const page = await context.newPage();
  const pageErrors = [];
  page.on('pageerror', (e) => pageErrors.push(String(e && e.stack ? e.stack : e)));

  await page.goto(pageUrl);
  await sleep(900);
  // hover the dropzone, then switch to English via Settings → Environment → Language
  await page.hover('#stageDropZone');
  await sleep(700);
  await setLang(page, 'en');
  await sleep(700);
  // open the 34-model baselines
  await page.click('#btnStageViewBaselines');
  await sleep(800);
  // cycle views: scatter → bar → rank
  await page.click('#viewTabs .seg-btn[data-view="scatter"]');
  await sleep(900);
  await page.click('#viewTabs .seg-btn[data-view="bar"]');
  await sleep(900);
  await page.click('#viewTabs .seg-btn[data-view="rank"]');
  await sleep(900);
  // open the PNG card studio briefly
  await page.click('#btnOpenExport');
  await sleep(1200);
  await page.click('#btnCloseExport');
  await sleep(500);
  // open the Verify Receipt Hash dialog
  await page.click('#btnOpenSide');
  await sleep(500);
  await page.click('#sideVerify');
  await sleep(1400);
  await page.click('#btnVerifyDone');
  await sleep(500);

  const video = await page.video();
  await page.close();
  await context.close();
  const webm = path.join(tmpDir, 'demo.webm');
  await video.saveAs(webm);
  if (pageErrors.length) throw new Error('demo page errors: ' + pageErrors.join(' | '));

  const gif = path.join(assetsDir, 'demo.gif');
  const attempts = [
    { fps: 10, width: 960, colors: 128 },
    { fps: 8, width: 800, colors: 96 },
    { fps: 6, width: 720, colors: 64 }
  ];
  let ok = false;
  for (const a of attempts) {
    const vf = `fps=${a.fps},scale=${a.width}:-1:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors=${a.colors}:stats_mode=diff[p];[s1][p]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle`;
    execFileSync('ffmpeg', ['-y', '-loglevel', 'error', '-i', webm, '-vf', vf, '-loop', '0', gif]);
    const mb = fs.statSync(gif).size / (1024 * 1024);
    console.log(`demo.gif attempt fps=${a.fps} width=${a.width} colors=${a.colors} -> ${mb.toFixed(2)} MB`);
    if (mb <= 3.4) { ok = true; break; }
  }
  fs.rmSync(tmpDir, { recursive: true, force: true });
  if (!ok) throw new Error('demo.gif is still larger than 3.4 MB after downscaling attempts');
  const st = fs.statSync(gif);
  if (st.size < 200000) throw new Error('demo.gif suspiciously small: ' + st.size + ' bytes');
  return { name: 'docs/assets/demo.gif', bytes: st.size, sha256: sha256(gif) };
}

async function main() {
  fs.mkdirSync(assetsDir, { recursive: true });
  const browser = await chromium.launch({ headless: true });
  const browserVersion = browser.version();
  const { files, canvas } = await captureStills(browser);
  const gif = await captureDemoGif(browser);
  await browser.close();

  const all = [...files, gif];
  const manifest = {
    generated_at: new Date().toISOString(),
    source: 'ui/index.html rendered in headless Chromium (Playwright) on GitHub Actions ubuntu-latest; demo.gif encoded from a real Playwright video recording via ffmpeg',
    browser: `chromium (playwright) ${browserVersion}`,
    still_viewport: { width: 1440, height: 900, deviceScaleFactor: 2 },
    demo_viewport: { width: 1280, height: 720, deviceScaleFactor: 1 },
    canvas,
    files: all
  };
  fs.writeFileSync(path.join(assetsDir, 'manifest.json'), JSON.stringify(manifest, null, 2));
  console.log(`OK: ${all.length} assets + manifest.json written to docs/assets/`);
}

main().catch((e) => { console.error('SCREENSHOTS FAILED:', e); process.exit(1); });
