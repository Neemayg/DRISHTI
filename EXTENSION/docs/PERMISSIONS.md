# DRISHTI Extension Permissions

The DRISHTI extension adheres to a strict permission-minimization philosophy.

## Requested Permissions

### 1. `storage`
**Reason:** Required to persist user preferences (e.g., API endpoint URL, dark mode preference, authentication token if added).
**Risk:** Low. Data is isolated to the extension.

## Omitted Permissions (Explicitly Excluded)

### `activeTab` / `scripting`
**Reason:** The MVP does not read or modify the current webpage. It only displays intelligence fetched from the DRISHTI backend. We do not want access to the user's browsing context.

### `nativeMessaging`
**Reason:** While communicating with the Rust CLI is a future goal, the MVP will use standard HTTP REST calls to a local API service to keep the architecture simple.

### Host Permissions (`<all_urls>`)
**Reason:** Excluded to protect user privacy. The extension only needs to communicate with the specific DRISHTI API endpoint (e.g., `http://localhost:*` or a specific configured backend).
