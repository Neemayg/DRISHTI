import axios from 'axios';
import { ENV } from '../../app/config/env';

export const apiClient = axios.create({
  baseURL: ENV.API_URL,
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json',
  },
});

// Request interceptor for auth/token handling
apiClient.interceptors.request.use(
  (config) => {
    // In a real app, grab token from secure storage here
    const token = 'mock-auth-token-123';
    if (token) {
      config.headers.Authorization = `Bearer ${token}`;
    }
    return config;
  },
  (error) => Promise.reject(error)
);

// Response interceptor for generic error handling
apiClient.interceptors.response.use(
  (response) => response,
  (error) => {
    // Log failures without crashing
    console.warn('[API Client] Request failed:', error.message);
    return Promise.reject(error);
  }
);
