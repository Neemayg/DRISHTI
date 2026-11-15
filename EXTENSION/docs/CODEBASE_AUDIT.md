# DRISHTI Extension Codebase Audit

## 1. Current Structure
The extension directory contains a basic scaffolded Manifest V3 architecture with a `popup` and `background` service worker. The build system is a minimal TypeScript `tsc` compiler configuration.

## 2. Current Technology
- **Manifest:** V3
- **Language:** TypeScript
- **UI:** Vanilla HTML/CSS (No frameworks like React/Vue, which aligns perfectly with the "lightweight" requirement).
- **Build System:** `tsc` script defined in `package.json`.

## 3. What Works
- Developer Mode unpacking works (`npm run build` generates a clean `dist/` folder).
- The `popup.html` UI is styled and successfully requests threat data via standard Chrome messaging (`GET_CURRENT_THREAT`).
- Permissions are strictly minimized to `storage` (adhering to the least-privilege principle). No `activeTab` or `<all_urls>` host permissions exist.

## 4. What Is Incorrect / Weak Assumptions
- **Mock Data Contract:** The current mocked `ThreatResult` in the service worker has slightly varying fields compared to the canonical ML model schema (e.g. `incident_id`, `decision_state` are missing).
- **Decision State:** The popup has an "Isolate Host" button, but it does not transmit a human decision back to the backend (i.e. `SET_DECISION` is not implemented).
- **Error Handling:** API failure behavior exists visually, but the retry mechanisms are not robust.

## 5. What To Retain
- The vanilla HTML/CSS UI approach (it is fast, compact, and avoids heavy dependencies).
- The Manifest V3 setup.
- The `shared/types.ts` typed communication model.

## 6. What To Replace
- The mock JSON payload must be expanded to perfectly match the canonical `ThreatResult` defined in the architecture spec (including `incident_id`, `timestamp`, `decision_state`).
- The `popup.html` layout needs to explicitly accommodate the four required decision buttons: [Investigate], [Approve], [Reject], [Defer].

## 7. What Is Missing
- True API integration (`fetch` to the Rust CLI backend).
- `DEMO_MODE` toggle mechanisms (to fallback to mocks during the pitch if the backend crashes).
- Robust state management for the human decision lifecycle (Pending -> Approved).
