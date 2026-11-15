import { palette } from './tokens/colors';

export const darkTheme = {
  colors: {
    background: palette.obsidian,
    surface: palette.deepCharcoal,
    surfaceHighlight: palette.graphite,
    primary: palette.controlledCyan,
    secondary: palette.electricBlue,
    text: palette.warmWhite,
    textMuted: palette.warmNeutralGray,
    
    // Semantic
    success: palette.emerald,
    warning: palette.amber,
    critical: palette.red,
    
    border: palette.graphite,
  },
  spacing: {
    xs: 4,
    sm: 8,
    md: 16,
    lg: 24,
    xl: 32,
  },
  typography: {
    fontFamily: 'System', // Will configure fonts later
  }
};

export type Theme = typeof darkTheme;
