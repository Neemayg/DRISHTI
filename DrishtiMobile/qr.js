const QRCode = require('qrcode');
const fs = require('fs');
const path = require('path');

const url = 'exp://192.168.10.33:8081';
const outputPath = '/Users/anika/.gemini/antigravity-ide/brain/96ed489f-c545-4ad3-b3e6-fef7ab90a9b4/scratch/qr.png';

// Ensure dir exists
const dir = path.dirname(outputPath);
if (!fs.existsSync(dir)){
    fs.mkdirSync(dir, { recursive: true });
}

QRCode.toFile(outputPath, url, {
  color: {
    dark: '#000000',  // Black dots
    light: '#FFFFFF' // White background
  }
}, function (err) {
  if (err) throw err;
  console.log('QR code saved!');
});
