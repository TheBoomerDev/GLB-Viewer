import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { getEditableMaterialSlots } from '../src/editor/MaterialSlots.js';
import { MAX_ZOOM_PERCENT, MIN_ZOOM_PERCENT, ZOOM_STEP_PERCENT, nextZoomPercent } from '../src/editor/ZoomLevel.js';

test('material controls resolve original GLB materials while temporary viewport shading is active', () => {
  const original = { name: 'GLB material' };
  const temporary = { name: 'wireframe material' };
  const mesh = { isMesh: true, material: temporary };
  const originals = new Map([[mesh, original]]);
  assert.deepEqual(getEditableMaterialSlots(mesh, originals), [original]);
});

test('material controls preserve multi-material slots and ignore non-mesh selections', () => {
  const materials = [{ name: 'slot A' }, { name: 'slot B' }];
  const mesh = { isMesh: true, material: { name: 'temporary' } };
  assert.deepEqual(getEditableMaterialSlots(mesh, new Map([[mesh, materials]])), materials);
  assert.deepEqual(getEditableMaterialSlots({ isMesh: false, material: materials[0] }, new Map()), []);
  assert.deepEqual(getEditableMaterialSlots(null, new Map()), []);
});

test('zoom changes in steady 15-point increments and clamps at 25%-300%', () => {
  assert.equal(ZOOM_STEP_PERCENT, 15);
  assert.equal(nextZoomPercent(100, 1), 115);
  assert.equal(nextZoomPercent(115, -1), 100);
  assert.equal(nextZoomPercent(295, 1), MAX_ZOOM_PERCENT);
  assert.equal(nextZoomPercent(25, -1), MIN_ZOOM_PERCENT);
  assert.throws(() => nextZoomPercent(100, 0), /direction/);
});

const viewerSource = readFileSync(new URL('../viewer.html', import.meta.url), 'utf8');

test('projection switch updates the active camera used by the render loop and resize handler', () => {
  assert.match(viewerSource, /controls\.object=next;activeCamera=next;useOrthographic=orthographic/);
  assert.equal((viewerSource.match(/renderer\.render\(scene, activeCamera\)/g) || []).length, 2);
  assert.match(viewerSource, /if\(useOrthographic\)syncOrthographicFrustum\(\)/);
  assert.match(viewerSource, /viewportWorkspace\.camera=next;transformGizmo\.camera=next;orbitPreview\.camera=next/);
});

test('zoom controls are visible, labelled, bounded and available through commands', () => {
  assert.match(viewerSource, /id="zoom-controls"/);
  assert.match(viewerSource, /aria-label="Zoom in"/);
  assert.match(viewerSource, /aria-label="Zoom out"/);
  assert.match(viewerSource, /Increase viewport zoom by 15%/);
  assert.match(viewerSource, /Decrease viewport zoom by 15%/);
  assert.match(viewerSource, /Maximum zoom is 300%/);
  assert.match(viewerSource, /Minimum zoom is 25%/);
});

test('viewport toolbar can be collapsed and expanded accessibly', () => {
  assert.match(viewerSource, /id="toolbar-toggle"[^>]*aria-expanded="true"[^>]*aria-controls="toolbar-actions"/);
  assert.match(viewerSource, /function setToolbarCollapsed\(collapsed\)/);
  assert.match(viewerSource, /toolbar\.classList\.toggle\('is-collapsed',collapsed\)/);
  assert.match(viewerSource, /glb-viewer-toolbar-collapsed/);
  assert.match(viewerSource, /aria-label',collapsed\?'Expand toolbar':'Collapse toolbar'/);
});

test('viewport toolbar uses semantic SVG icons for each action', () => {
  assert.match(viewerSource, /'screenshot':'<path d="M4 7h3/);
  assert.match(viewerSource, /'file-picker-btn':'<path d="M3 7/);
  assert.match(viewerSource, /'validate-model-btn':'<path d="m5 12/);
  assert.match(viewerSource, /'export-glb-btn':'<path d="M12 3v12/);
  assert.match(viewerSource, /'projection-toggle':'<path d="M3 7/);
  assert.match(viewerSource, /toolbar-action-icon/);
});

test('dynamic toolbar labels update without replacing their SVG icons', () => {
  assert.match(viewerSource, /function setToolbarButtonLabel\(id,label\)/);
  assert.match(viewerSource, /setToolbarButtonLabel\('projection-toggle'/);
  assert.match(viewerSource, /setToolbarButtonLabel\('bg-toggle'/);
  assert.match(viewerSource, /setToolbarButtonLabel\('orbit-preview-btn'/);
  assert.match(viewerSource, /const labelNode=button\?\.querySelector\('\.toolbar-action-label'\)/);
  assert.match(viewerSource, /if\(labelNode\)labelNode\.textContent=label/);
  assert.match(viewerSource, /button\.replaceChildren\(icon,text\)/);
  const labelUpdater = viewerSource.match(/function setToolbarButtonLabel\(id,label\) \{([\s\S]*?)\n\}/)?.[1] || '';
  assert.match(labelUpdater, /labelNode\.textContent=label/);
  assert.doesNotMatch(labelUpdater, /button\.textContent\s*=|button\.replaceChildren\(/);
});

test('viewport toolbar is a grouped tool dock with a useful expanded and compact state', () => {
  for (const group of ['File','Export','Camera','Interaction','Utilities']) {
    assert.match(viewerSource, new RegExp('class="toolbar-group" aria-label="'+group+'"'));
  }
  assert.match(viewerSource, /#toolbar \{[^}]*width:204px/s);
  assert.match(viewerSource, /#toolbar\.is-collapsed \{ width:48px; \}/);
  assert.match(viewerSource, /querySelectorAll\('#toolbar-actions button\[data-toolbar-action\]'\)/);
});

test('pan mode changes the viewport cursor and preserves its semantic icon', () => {
  assert.match(viewerSource, /#canvas\.pan-mode \{ cursor:grab; \}/);
  assert.match(viewerSource, /#canvas\.pan-mode:active \{ cursor:grabbing; \}/);
  assert.match(viewerSource, /renderer\.domElement\.classList\.toggle\('pan-mode',panMode\)/);
  assert.match(viewerSource, /setToolbarButtonLabel\('pan-mode-btn',panMode\?/);
  assert.doesNotMatch(viewerSource, /button\.classList\.toggle\('active',panMode\); button\.textContent=/);
});

test('inspect tab uses aligned label-value rows across its data sections', () => {
  assert.match(viewerSource, /id="skeleton-summary" class="inspect-detail-list"/);
  assert.match(viewerSource, /id="uv-summary" class="inspect-detail-list"/);
  assert.match(viewerSource, /className='inspect-detail-list'/);
  assert.match(viewerSource, /\['Geometry type',detail\.geometryType\]/);
  assert.match(viewerSource, /\['Attributes',flags\.join/);
  assert.match(viewerSource, /\.inspect-detail-list \{ display:grid; grid-template-columns/);
});
