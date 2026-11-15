# DRISHTI Extension Security Model

## 1. Extension Permissions
The extension requests only `storage` permissions. It does not request `activeTab` or host permissions, eliminating the risk of the extension silently reading the user's browsing activity.

## 2. XSS / DOM Injection
The extension UI uses modern frontend practices (e.g., standard DOM manipulation or a safe framework) that automatically escape text. Threat explanations from the backend are treated as plain text, mitigating cross-site scripting (XSS) risks.

## 3. Token Storage
If authentication is added, tokens will be stored in `chrome.storage.local`, which is isolated from webpages and other extensions.

## 4. Sensitive Data Exposure
The extension acts as a viewer for security intelligence. It does not independently collect or transmit telemetry to external servers. All API requests are strictly bound to the configured DRISHTI endpoint.

## 5. Trust in Page Content
The extension does not trust arbitrary page content. In future versions where context-menu scanning is enabled, the selected text is passed to the DRISHTI backend for analysis; the extension itself does not parse or execute the text.
