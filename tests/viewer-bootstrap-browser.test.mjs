import { chromium } from 'playwright';
import http from 'node:http';
import fs from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const samplePath = path.join(root, 'sample', 'ring.glb');
const mime = new Map([
  ['.html', 'text/html; charset=utf-8'],
  ['.js', 'text/javascript; charset=utf-8'],
  ['.mjs', 'text/javascript; charset=utf-8'],
  ['.css', 'text/css; charset=utf-8'],
  ['.json', 'application/json; charset=utf-8'],
  ['.wasm', 'application/wasm'],
  ['.glb', 'model/gltf-binary'],
  ['.png', 'image/png'],
  ['.svg', 'image/svg+xml']
]);

const server = http.createServer(async (request, response) => {
  try {
    const url = new URL(request.url || '/', 'http://127.0.0.1');
    if (url.pathname === '/__heartbeat' || url.pathname === '/favicon.ico') {
      response.writeHead(204);
      response.end();
      return;
    }
    if (url.pathname === '/__model') {
      if ((request.headers.referer || '').includes('missing=1')) {
        response.writeHead(404, { 'Content-Type': 'text/plain' });
        response.end('No model supplied');
        return;
      }
      const bytes = await fs.readFile(samplePath);
      response.writeHead(200, { 'Content-Type': 'model/gltf-binary', 'Cache-Control': 'no-store' });
      response.end(bytes);
      return;
    }
    const pathname = decodeURIComponent(url.pathname === '/' ? '/viewer.html' : url.pathname);
    const filename = path.resolve(root, '.' + pathname);
    if (filename !== root && !filename.startsWith(root + path.sep)) {
      response.writeHead(403); response.end('Forbidden'); return;
    }
    const bytes = await fs.readFile(filename);
    response.writeHead(200, {
      'Content-Type': mime.get(path.extname(filename).toLowerCase()) || 'application/octet-stream',
      'Cache-Control': 'no-store'
    });
    response.end(bytes);
  } catch (error) {
    response.writeHead(404, { 'Content-Type': 'text/plain' });
    response.end('Not found');
  }
});

let browser;
try {
  await new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', resolve);
  });
  const address = server.address();
  browser = await chromium.launch({
    headless: true,
    args: ['--enable-webgl', '--use-gl=angle', '--use-angle=swiftshader', '--no-sandbox']
  });

  async function openViewer(query) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
    const errors = [];
    page.on('pageerror', error => errors.push(error.stack || error.message));
    page.on('console', message => {
      if (message.type() === 'error' && !message.text().includes('status of 404 (Not Found)')) {
        errors.push('console: ' + message.text());
      }
    });
    page.on('response', response => {
      const pathname = new URL(response.url()).pathname;
      if (!response.ok() && pathname !== '/__model' && pathname !== '/favicon.ico') {
        errors.push('HTTP ' + response.status() + ': ' + response.url());
      }
    });
    page.on('requestfailed', request => errors.push('request failed: ' + request.url() + ' — ' + request.failure()?.errorText));
    await page.goto(`http://127.0.0.1:${address.port}/viewer.html?${query}`, { waitUntil: 'domcontentloaded' });
    await page.waitForFunction(() => window.__GLB_VIEWER_BOOTED__ === true, null, { timeout: 30000 })
      .catch(() => {
        throw new Error('Viewer application did not finish booting. ' + errors.join(' | '));
      });
    return { page, errors };
  }

  {
    const { page, errors } = await openViewer('test=1&open=1');
    await page.waitForFunction(() => Boolean(window.__GLB_VIEWER_TEST__?.currentModel), null, { timeout: 30000 });
    if (errors.length) throw new Error('Selected-model startup emitted browser errors: ' + errors.join(' | '));

    // Materials should select the first editable mesh when nothing is selected.
    await page.locator('[data-workspace="materials"]').click();
    await page.waitForFunction(() => {
      const input = document.getElementById('material-metalness');
      return input && !input.disabled;
    }, null, { timeout: 5000 });
    if (await page.locator('#material-roughness').isDisabled()) throw new Error('Roughness control stayed disabled after opening Materials.');
    console.log('PASS: Materials workspace selects an editable mesh and enables PBR controls.');

    // The expanded toolbar is a labelled, grouped dock; collapsed mode is a compact icon rail.
    const toolbar = page.locator('#toolbar');
    const toolbarBounds = await toolbar.boundingBox();
    if (!toolbarBounds || toolbarBounds.x + toolbarBounds.width > 1280 || toolbarBounds.y < 0 || toolbarBounds.y + toolbarBounds.height > 800) throw new Error('Toolbar extends beyond the viewport.');
    if (Math.round(toolbarBounds.width) < 180) throw new Error('Expanded toolbar is still an icon-only strip.');
    for (const group of ['File', 'Export', 'Camera', 'Interaction', 'Utilities']) {
      if (!(await toolbar.locator('.toolbar-group[aria-label="' + group + '"]').isVisible())) throw new Error('Missing visible toolbar group: ' + group);
    }
    if (!(await page.locator('#frame-all-btn .toolbar-action-label').isVisible())) throw new Error('Expanded toolbar does not show persistent action labels.');
    await page.locator('#toolbar-toggle').click();
    if (!(await toolbar.evaluate(element => element.classList.contains('is-collapsed')))) throw new Error('Toolbar did not collapse.');
    if (Math.round((await toolbar.boundingBox()).width) > 60) throw new Error('Collapsed toolbar did not become compact.');
    await page.locator('#toolbar-toggle').click();
    if (await toolbar.evaluate(element => element.classList.contains('is-collapsed'))) throw new Error('Toolbar did not expand.');
    console.log('PASS: Expanded tool dock shows grouped labels; collapsed mode becomes a compact icon rail.');

    await page.locator('#pan-mode-btn').click();
    const panCursor = await page.locator('#canvas').evaluate(element => getComputedStyle(element).cursor);
    if (panCursor !== 'grab') throw new Error('Pan mode did not change the viewport cursor to grab.');
    if (!(await page.locator('#pan-mode-btn .toolbar-action-icon svg').count())) throw new Error('Pan mode removed its semantic icon.');
    await page.locator('#pan-mode-btn').click();
    const normalCursor = await page.locator('#canvas').evaluate(element => getComputedStyle(element).cursor);
    if (normalCursor === 'grab') throw new Error('Exiting pan mode did not restore the viewport cursor.');
    console.log('PASS: Pan mode switches grab cursor and preserves the toolbar icon.');

    // Khronos may be absent in a source checkout; the failure state must still
    // leave the dialog interactive and provide a downloadable diagnostic report.
    await page.locator('#validate-model-btn').click();
    await page.waitForFunction(() => {
      const summary = document.getElementById('validation-summary')?.textContent || '';
      return !summary.includes('Loading the official Khronos validator');
    }, null, { timeout: 30000 });
    if (await page.locator('#validation-dialog').evaluate(element => getComputedStyle(element).pointerEvents) !== 'auto') {
      throw new Error('Validation dialog is not accepting pointer input.');
    }
    if (await page.locator('#validation-download').isDisabled()) throw new Error('Validation failure did not provide a downloadable report.');
    const downloadPromise = page.waitForEvent('download');
    // The handler creates a blob URL and clicks a temporary download anchor.
    // Trigger the button in-page so Playwright does not wait for a navigation
    // that is not part of this download flow.
    await page.locator('#validation-download').evaluate(button => button.click());
    const download = await downloadPromise;
    if (!download.suggestedFilename().endsWith('.validation.report.json')) {
      throw new Error('Validation report download used an unexpected filename: ' + download.suggestedFilename());
    }
    await page.locator('#validation-close').click();
    if (await page.locator('#validation-dialog').evaluate(element => element.open)) throw new Error('Validation dialog close button did not dismiss the dialog.');
    console.log('PASS: Validation error dialog remains interactive and downloads a failure report.');

    await page.locator('[data-workspace="inspect"]').click();
    for (const selector of ['#model-inspection', '#skeleton-summary', '#uv-summary']) {
      const display = await page.locator(selector).evaluate(element => getComputedStyle(element).display);
      if (display !== 'grid') throw new Error(selector + ' is not arranged in a side-by-side label/value grid.');
    }
    const geometryDetail = page.locator('#geometry-inspection .inspect-detail-list').first();
    if (!(await geometryDetail.isVisible())) throw new Error('Geometry details are not rendered as label/value rows.');
    const geometryColumns = await geometryDetail.evaluate(element => getComputedStyle(element).gridTemplateColumns);
    if (!geometryColumns || geometryColumns === 'none') throw new Error('Geometry detail labels and values are not aligned in columns.');
    console.log('PASS: Model, skeleton, UV and geometry inspection use aligned label/value rows.');

    console.log('PASS: selected /__model file loads through the desktop startup route.');
    await page.close();
  }

  {
    const { page, errors } = await openViewer('test=1&open=1&missing=1');
    await page.waitForFunction(() => {
      const error = document.getElementById('error');
      return window.__GLB_VIEWER_TEST__?.currentModel === null && error && getComputedStyle(error).display !== 'none';
    }, null, { timeout: 10000 });
    const errorOverlay = await page.locator('#error').evaluate(element => getComputedStyle(element).display !== 'none');
    if (!errorOverlay) throw new Error('Expected the missing-model startup to show the model error state.');

    // Verify the toolbar button invokes the hidden file input, then assign the
    // fixture directly. Waiting for Chromium's native filechooser event is
    // flaky in headless Windows CI (the same workflow can pass on PR and fail
    // on the subsequent push despite identical source).
    await page.locator('#file-input').evaluate(input => {
      input.addEventListener('click', () => {
        window.__GLB_VIEWER_FILE_PICKER_OPENED__ = true;
      }, { once: true });
    });
    await page.locator('#file-picker-btn').click();
    await page.waitForFunction(() => window.__GLB_VIEWER_FILE_PICKER_OPENED__ === true);
    await page.locator('#file-input').setInputFiles(samplePath);
    await page.waitForFunction(() => Boolean(window.__GLB_VIEWER_TEST__?.currentModel), null, { timeout: 30000 });
    if (errors.length) throw new Error('Open GLB after an empty startup emitted browser errors: ' + errors.join(' | '));
    console.log('PASS: Open GLB remains usable when startup has no model and loads a chosen file.');
    await page.close();
  }
} finally {
  if (browser) await browser.close();
  await new Promise(resolve => server.close(resolve));
}
