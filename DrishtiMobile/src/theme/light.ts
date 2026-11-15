import { palette } from './tokens/colors';
import { Theme } from './dark';

export const lightTheme: Theme = {
  colors: {
    background: palette.warmWhite,
    surface: palette.ivory,
    surfaceHighlight: palette.warmNeutralGray,
    primary: palette.burntOrange,
    secondary: palette.terracotta,
    text: palette.espressoBrown,
    textMuted: palette.graphite,
    
    // Semantic
    success: palette.emerald,
    warning: palette.amber,
    critical: palette.red,
    
    border: palette.warmNeutralGray,
  },
  spacing: {
    xs: 4,
    sm: 8,
    md: 16,
    lg: 24,
    xl: 32,
  },
  typography: {
    fontFamily: 'System', 
  }
};
