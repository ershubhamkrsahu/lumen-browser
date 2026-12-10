import { useRef } from 'react';
import type { KeyboardEvent, ReactNode } from 'react';

export type SegmentedOption<T extends string> = {
  value: T;
  label: string;
  icon?: ReactNode;
  disabled?: boolean;
};

type SegmentedControlProps<T extends string> = {
  value: T;
  options: ReadonlyArray<SegmentedOption<T>>;
  onChange: (value: T) => void;
  label: string;
  size?: 'sm' | 'md';
  disabled?: boolean;
  className?: string;
};

/**
 * A small mutually exclusive choice. Arrow keys move the selection, Home/End
 * jump to the edges, and only the selected radio is in the tab order.
 */
export function SegmentedControl<T extends string>({
  value,
  options,
  onChange,
  label,
  size = 'md',
  disabled = false,
  className = '',
}: SegmentedControlProps<T>) {
  const buttons = useRef<Array<HTMLButtonElement | null>>([]);

  const move = (direction: 1 | -1) => {
    const enabled = options.filter((option) => !option.disabled && !disabled);
    if (enabled.length === 0) return;
    const current = Math.max(0, enabled.findIndex((option) => option.value === value));
    const next = enabled[(current + direction + enabled.length) % enabled.length];
    onChange(next.value);
    const index = options.findIndex((option) => option.value === next.value);
    buttons.current[index]?.focus();
  };

  const onKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'ArrowRight' || event.key === 'ArrowDown') {
      event.preventDefault();
      move(1);
    } else if (event.key === 'ArrowLeft' || event.key === 'ArrowUp') {
      event.preventDefault();
      move(-1);
    } else if (event.key === 'Home' || event.key === 'End') {
      event.preventDefault();
      const enabled = options.filter((option) => !option.disabled && !disabled);
      const next = event.key === 'Home' ? enabled[0] : enabled[enabled.length - 1];
      if (next) {
        onChange(next.value);
        buttons.current[options.findIndex((option) => option.value === next.value)]?.focus();
      }
    }
  };

  return (
    <div
      role="radiogroup"
      aria-label={label}
      className={['ui-segmented', `ui-size-${size}`, className].filter(Boolean).join(' ')}
      onKeyDown={onKeyDown}
    >
      {options.map((option, index) => {
        const selected = option.value === value;
        return (
          <button
            key={option.value}
            ref={(node) => {
              buttons.current[index] = node;
            }}
            type="button"
            role="radio"
            aria-checked={selected}
            tabIndex={selected ? 0 : -1}
            disabled={disabled || option.disabled}
            className="ui-segmented__item"
            onClick={() => onChange(option.value)}
          >
            {option.icon}
            {option.label}
          </button>
        );
      })}
    </div>
  );
}
