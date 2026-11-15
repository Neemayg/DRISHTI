import React from 'react';
import { render } from '@testing-library/react-native';
import { LoadingState } from '../LoadingState';

describe('LoadingState', () => {
  it('should render the default loading message', () => {
    const { getByText } = render(<LoadingState />);
    expect(getByText('Bringing security signals into focus...')).toBeTruthy();
  });

  it('should render a custom message if provided', () => {
    const { getByText } = render(<LoadingState message="Custom loading text..." />);
    expect(getByText('Custom loading text...')).toBeTruthy();
  });
});
