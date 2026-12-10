import { Minus, Plus } from 'lucide-react';
import { Icon } from './Icon';

type StepperProps = {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  format?: (value: number) => string;
  onChange: (value: number) => void;
  disabled?: boolean;
};

export function Stepper({
  label,
  value,
  min,
  max,
  step = 1,
  format,
  onChange,
  disabled = false,
}: StepperProps) {
  const clamped = Math.min(max, Math.max(min, value));
  const dec = () => onChange(Math.max(min, clamped - step));
  const inc = () => onChange(Math.min(max, clamped + step));
  return (
    <div className="ui-stepper" role="group" aria-label={label}>
      <span className="ui-stepper__value">{format ? format(clamped) : clamped}</span>
      <div className="ui-stepper__controls">
        <button
          type="button"
          className="ui-stepper__button"
          aria-label={`Decrease ${label}`}
          disabled={disabled || clamped <= min}
          onClick={dec}
        >
          <Icon as={Minus} size="xs" />
        </button>
        <span className="ui-stepper__divider" aria-hidden="true" />
        <button
          type="button"
          className="ui-stepper__button"
          aria-label={`Increase ${label}`}
          disabled={disabled || clamped >= max}
          onClick={inc}
        >
          <Icon as={Plus} size="xs" />
        </button>
      </div>
    </div>
  );
}
