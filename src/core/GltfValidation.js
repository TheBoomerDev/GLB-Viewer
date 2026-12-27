const VALIDATOR_VERSION = '2.0.0-dev.3.10';

const COMPRESSION_FEATURES = Object.freeze([
  { extension: 'KHR_draco_mesh_compression', label: 'Draco geometry', decoder: 'Bundled Draco WASM decoder' },
  { extension: 'EXT_meshopt_compression', label: 'Meshopt geometry', decoder: 'Bundled Meshopt decoder' },
  { extension: 'KHR_texture_basisu', label: 'KTX2 / Basis textures', decoder: 'Bundled Basis Universal transcoder' }
]);

let validatorPromise;

function loadBrowserValidator() {
  return new Promise((resolve, reject) => {
    const script = document.createElement('script');
    const exportedApi = {};
    const previousDescriptor = Object.getOwnPropertyDescriptor(window, 'exports');
    const restoreExports = () => {
      if (previousDescriptor) Object.defineProperty(window, 'exports', previousDescriptor);
      else delete window.exports;
    };
    try {
      Object.defineProperty(window, 'exports', {
        configurable: true,
        enumerable: false,
        writable: true,
        value: exportedApi
      });
    } catch (error) {
      reject(new Error('Could not prepare the Khronos Validator browser module: ' + error.message));
      return;
    }
    script.async = true;
    script.src = new URL('../../gltf-validator/gltf_validator.dart.js', import.meta.url).href;
    script.onload = () => {
      restoreExports();
      script.remove();
      if (typeof exportedApi.validateBytes !== 'function' || typeof exportedApi.version !== 'function') {
        reject(new Error('The Khronos Validator runtime did not expose its expected API.'));
      } else resolve(exportedApi);
    };
    script.onerror = () => {
      restoreExports();
      script.remove();
      reject(new Error('The offline Khronos Validator runtime could not be loaded.'));
    };
    document.head.appendChild(script);
  });
}

export function loadKhronosValidator() {
  if (!validatorPromise) {
    const load = typeof document !== 'undefined'
      ? loadBrowserValidator()
      : import('../../gltf-validator/module.mjs');
    validatorPromise = Promise.resolve(load).then((validator) => {
      if (typeof validator.validateBytes !== 'function' || typeof validator.version !== 'function') {
        throw new Error('The installed Khronos Validator package does not expose the expected API.');
      }
      return validator;
    }).catch((error) => {
      validatorPromise = null;
      throw new Error('The local Khronos glTF Validator runtime is missing or could not be loaded. In a source checkout, run scripts/install-validator.ps1 on Windows or scripts/install-validator.sh on Linux/macOS. In the installed desktop app, relaunch after the updater finishes. ' + (error?.message || ''));
    });
  }
  return validatorPromise;
}

export async function validateGltfAsset(bytes, options = {}) {
  const validator = await loadKhronosValidator();
  const input = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes);
  const validationOptions = {
    uri: options.uri || 'model.glb',
    format: options.format === 'gltf' ? 'gltf' : 'glb',
    writeTimestamp: false,
    maxIssues: 0
  };
  if (typeof options.externalResourceFunction === 'function') {
    validationOptions.externalResourceFunction = options.externalResourceFunction;
  }
  return validator.validateBytes(input, validationOptions);
}

export function inspectCompressionCompatibility(document) {
  const used = new Set([
    ...(Array.isArray(document?.extensionsUsed) ? document.extensionsUsed : []),
    ...(Array.isArray(document?.extensionsRequired) ? document.extensionsRequired : [])
  ]);
  const scanExtensions = (value) => {
    if (!value || typeof value !== 'object') return;
    if (value.extensions && typeof value.extensions === 'object' && !Array.isArray(value.extensions)) {
      Object.keys(value.extensions).forEach((extension) => used.add(extension));
    }
    if (Array.isArray(value)) value.forEach(scanExtensions);
    else Object.values(value).forEach(scanExtensions);
  };
  scanExtensions(document);
  const required = Array.isArray(document?.extensionsRequired) ? document.extensionsRequired : [];
  const features = COMPRESSION_FEATURES.filter((feature) => used.has(feature.extension));
  const unsupportedCompression = [...used].filter((extension) =>
    /draco|meshopt|basis|compress/i.test(extension) &&
    !COMPRESSION_FEATURES.some((feature) => feature.extension === extension)
  );
  const lines = features.map((feature) => feature.label + ' — ' + feature.decoder + ' ready.');
  if (unsupportedCompression.length) {
    lines.push('Additional compression extensions need a dedicated decoder: ' + unsupportedCompression.join(', ') + '.');
  }
  if (!features.length && !unsupportedCompression.length) lines.push('No recognised compressed-asset extensions are declared.');
  const requiredUnknown = required.filter((extension) => unsupportedCompression.includes(extension));
  if (requiredUnknown.length) lines.push('Required but unsupported compression: ' + requiredUnknown.join(', ') + '.');
  return { features, unsupportedCompression, requiredUnknown, summary: lines.join(' ') };
}

export const khronosValidatorVersion = VALIDATOR_VERSION;
