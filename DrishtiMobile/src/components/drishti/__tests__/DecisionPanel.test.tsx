import React from 'react';
import { render, fireEvent } from '@testing-library/react-native';
import { DecisionPanel } from '../DecisionPanel';

describe('DecisionPanel', () => {
  it('should render the approval and reject buttons when status is pending', () => {
    const mockOnDecision = jest.fn();
    const { getByText } = render(
      <DecisionPanel initialStatus="pending" onDecision={mockOnDecision} />
    );

    expect(getByText('APPROVE RECOMMENDATION')).toBeTruthy();
    expect(getByText('REJECT')).toBeTruthy();
  });

  it('should call onDecision when approve button is pressed', () => {
    const mockOnDecision = jest.fn();
    const { getByText } = render(
      <DecisionPanel initialStatus="pending" onDecision={mockOnDecision} />
    );

    fireEvent.press(getByText('APPROVE RECOMMENDATION'));
    expect(mockOnDecision).toHaveBeenCalledWith('approved');
  });

  it('should render the decision record if status is not pending', () => {
    const mockOnDecision = jest.fn();
    const { getByText } = render(
      <DecisionPanel initialStatus="approved" onDecision={mockOnDecision} />
    );

    expect(getByText('DECISION RECORD')).toBeTruthy();
    expect(getByText('APPROVED')).toBeTruthy();
  });
});
