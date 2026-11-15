// @ts-ignore
const isVite = typeof import.meta !== 'undefined' && import.meta.env;
const getApiUrl = () => {
  if (isVite) {
    // @ts-ignore
    return import.meta.env.VITE_API_URL || 'http://localhost:8000';
  }
  if (typeof process !== 'undefined' && process.env) {
    return process.env.EXPO_PUBLIC_API_URL || 'http://192.168.10.33:8000';
  }
  return 'http://localhost:8000';
};

export const ENV = {
  API_URL: getApiUrl(),
  USE_MOCKS: false, // Live ML Backend enabled
};
