# DRISHTI Extension Architecture

## 1. Purpose
The DRISHTI browser extension serves as an integration surface for DRISHTI intelligence. It brings security context directly into the browser workflow of security operators and developers without requiring them to switch to a separate SIEM dashboard.

## 2. Target User
Security operators, infrastructure engineers, and developers who are reviewing incidents, code, or alerts in browser-based environments (like GitHub, AWS Console, or internal tools) and need immediate threat context.

## 3. Primary Workflow
1. User clicks the DRISHTI extension icon.
2. The popup opens and requests the latest threat data from the local DRISHTI API/CLI backend.
3. The extension displays the threat classification, risk level, evidence, and explanation.
4. The user reads the recommendation and acknowledges the human decision.

## 4. Browser-Extension Responsibilities
- Rendering a compact, actionable UI (popup).
- Securely storing local extension preferences.
- Communicating with the DRISHTI API via typed messages.
- Formatting structured threat evidence into a readable view.

## 5. Backend/API Responsibilities
- The extension DOES NOT run machine learning models.
- The extension relies entirely on the DRISHTI backend (CLI/API) for threat detection, classification, scoring, and explanations.
- The backend serves as the source of truth for the `ThreatResult`.

## 6. Authentication Assumptions
- Initially, the extension will communicate with a local unauthenticated DRISHTI service (e.g., `localhost:5000`).
- Future integration may require a bearer token or API key to talk to a remote DRISHTI instance, stored securely in `chrome.storage.local`.

## 7. Data Flow
`Extension Popup` -> `Service Worker (Background)` -> `fetch(DRISHTI API)` -> `Service Worker` -> `Popup UI`

## 8. Permissions
Permissions are minimized. See `PERMISSIONS.md` for details. 
- No `activeTab` or `<all_urls>` host permissions are requested for the MVP, as the extension acts as a reader for the local DRISHTI API, not a page scraper.

## 9. Security Boundaries
- The extension cannot execute shell commands directly.
- The extension cannot write to the local filesystem.
- Threat recommendations are purely text; the extension cannot autonomously execute security responses.

## 10. Failure Behavior
- If the DRISHTI backend is unreachable, the UI displays a clear "Backend Offline" state.
- If an API timeout occurs, the UI displays an error and allows a manual retry.
- Missing data fields in `ThreatResult` fail gracefully with fallback text.

## 11. Future Expansion
- Potential integration with native messaging to communicate directly with the Rust CLI.
- Context-menu integrations for scanning specific selected text/IP addresses.
