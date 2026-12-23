# Security Policy

## Reporting a Vulnerability

Please **do not** report security vulnerabilities (such as parser crashes/DoS, XSS in generated HTML/JS, path traversal in `maxel dev`, or malicious `.glb` handling) via public GitHub Issues.

Instead, report them privately using **GitHub Security Advisories**:
1. Open the **Security** tab of this repository.
2. Click **Report a vulnerability**.
3. Provide a minimal `.maxel` or `.glb` reproducer and the version/commit you tested.

We will acknowledge reports as quickly as possible and coordinate a fix before public disclosure.

## Scope

In scope:
- The `maxel` CLI compiler (`src/`)
- The generated runtime (`index.html`, `app.css`, `app.js`, `stage.js`)
- Local dev server (`maxel dev`) security (e.g. path traversal, XSS escaping)
- `.glb` parser safety (malformed binary bounds checks)
