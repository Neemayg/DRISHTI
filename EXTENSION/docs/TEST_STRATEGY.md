# DRISHTI Extension Test Strategy

The DRISHTI extension adheres to a minimal, high-leverage testing philosophy. 

## 1. Unit Testing
- **ThreatResult Parsing:** Validate that the shared TypeScript types (`types.ts`) accurately map to the DRISHTI JSON schema.
- **Message Handlers:** Ensure `service_worker.ts` correctly routes `GET_ACTIVE_THREAT` and `SET_DECISION` messages.

## 2. Integration Testing
- **API Mocking:** Verify the extension falls back to `DEMO_MODE` gracefully when `fetch('http://localhost:5000')` returns a 500 or times out.
- **Decision Submission:** Ensure clicking `[Approve]` fires a `SET_DECISION` message to the background script with the correct payload.

## 3. UI/State Testing
Manually or via Puppeteer verify the following states:
1. **Loading State:** Spinner is visible while fetching.
2. **Threat Present:** The UI correctly renders High/Medium/Low colors based on the `risk_score` (0-100).
3. **Empty State / No Threat:** Displays "No active threats detected."
4. **API Error:** Displays "DRISHTI local service is unavailable" with a Retry button.

## 4. Security Testing
- Verify no `innerHTML` injection of unescaped evidence strings.
- Verify `manifest.json` does not accidentally request `<all_urls>` or `activeTab`.
