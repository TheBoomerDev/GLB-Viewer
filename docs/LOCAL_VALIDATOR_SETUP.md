# Local Khronos Validator setup

The desktop updater stages the pinned official Khronos glTF Validator automatically. When running the viewer directly from a source checkout (for example, through a local development server), install the same offline runtime once:

**Windows PowerShell**

```powershell
.\scripts\install-validator.ps1
```

**Linux / macOS**

```sh
sh ./scripts/install-validator.sh
```

The scripts install the pinned `gltf-validator@2.0.0-dev.3.10` runtime into the repository's `gltf-validator/` directory. The viewer then loads it locally; validation does not require a runtime CDN request. The official package license and notices are installed alongside the runtime.

If validation still fails after installation, use **Download JSON report** in the validation dialog. A failed run now produces a diagnostic JSON report as well as a visible error message.
