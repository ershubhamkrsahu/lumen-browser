import { useEffect, useRef, useState } from 'react';
import type { ReactNode } from 'react';
import { Check, ChevronsUpDown } from 'lucide-react';
import { Icon } from './Icon';

export type PickerOption<T extends string = string> = {
  value: T;
  label: string;
  icon?: ReactNode;
};

type PickerProps<T extends string> = {
  label: string;
  value: T;
  options: readonly PickerOption<T>[];
  onChange: (value: T) => void;
  disabled?: boolean;
  className?: string;
};

export function Picker<T extends string>({
  label,
  value,
  options,
  onChange,
  disabled = false,
  className = '',
}: PickerProps<T>) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const selected = options.find((option) => option.value === value) ?? options[0];

  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault();
        setOpen(false);
        triggerRef.current?.focus();
      }
    };
    const onPointerDown = (event: PointerEvent) => {
      if (!rootRef.current?.contains(event.target as Node)) {
        setOpen(false);
      }
    };
    window.addEventListener('keydown', onKey);
    window.addEventListener('pointerdown', onPointerDown);
    return () => {
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('pointerdown', onPointerDown);
    };
  }, [open]);

  return (
    <div ref={rootRef} className={['ui-picker', className].filter(Boolean).join(' ')}>
      <button
        ref={triggerRef}
        type="button"
        className="ui-picker__trigger"
        aria-label={label}
        aria-haspopup="listbox"
        aria-expanded={open}
        disabled={disabled}
        onClick={() => setOpen((current) => !current)}
      >
        {selected?.icon ? <span className="ui-picker__icon">{selected.icon}</span> : null}
        <span className="ui-picker__label">{selected?.label ?? ''}</span>
        <Icon as={ChevronsUpDown} size="xs" className="ui-picker__chevron" />
      </button>
      {open ? (
        <div className="ui-popover ui-picker__menu" role="listbox" aria-label={label}>
          {options.map((option) => {
            const isSelected = option.value === value;
            return (
              <button
                key={option.value}
                type="button"
                role="option"
                aria-selected={isSelected}
                className={`ui-picker__option${isSelected ? ' ui-selected' : ''}`}
                onClick={() => {
                  onChange(option.value);
                  setOpen(false);
                  triggerRef.current?.focus();
                }}
              >
                <span className="ui-picker__check">
                  {isSelected ? <Icon as={Check} size="xs" /> : null}
                </span>
                {option.icon ? <span className="ui-picker__icon">{option.icon}</span> : null}
                <span className="ui-picker__option-label">{option.label}</span>
              </button>
            );
          })}
        </div>
      ) : null}
    </div>
  );
}
