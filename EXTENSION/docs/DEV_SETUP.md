# Developer Setup Guide

To install and build the DRISHTI Extension locally:

## Prerequisites
- Node.js (v18+)
- Chromium-based browser (Chrome, Edge, Brave)

## 1. Install & Build
Open your terminal in the `EXTENSION` directory:
```bash
npm install
npm run build
```
*Note: The `build` script uses `tsc` to compile TypeScript and copies HTML/JSON files into the `dist/` directory.*

## 2. Load the Extension
1. Open your browser and navigate to `chrome://extensions/`
2. Enable **Developer Mode** in the top right.
3. Click **Load unpacked**.
4. Select the `Synapse-Innovators/EXTENSION/dist` folder.

## 3. Development Workflow
During development, run the watch command to auto-compile TypeScript changes:
```bash
npm run watch
```
When you change an HTML or TypeScript file, click the **Reload** icon on the DRISHTI extension card in `chrome://extensions/` to apply the changes.

## 4. Connecting to Local DRISHTI API
By default, the extension assumes the DRISHTI backend is running at `http://localhost:5000`. If this is offline, the extension will fall back to Demo Mode (returning a mocked ThreatResult).
