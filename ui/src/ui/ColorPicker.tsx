import type { CSSProperties } from 'react';

const PRESETS = [
  ['#A65A3A', 'Copper'],
  ['#10B981', 'Emerald'],
  ['#F59E0B', 'Amber'],
  ['#F43F5E', 'Rose'],
  ['#6B7280', 'Monochrome'],
] as const;

type ColorPickerProps = {
  value: string;
  onChange: (value: string) => void;
  label?: string;
};

/** Restrained preset swatches plus a native custom-colour input. */
export function ColorPicker({ value, onChange, label = 'Accent colour' }: ColorPickerProps) {
  const normalized = value.toUpperCase();
  return (
    <div className="ui-color-picker" role="group" aria-label={label}>
      {PRESETS.map(([accent, name]) => (
        <button
          key={accent}
          type="button"
          className="ui-color-picker__swatch"
          aria-label={name}
          aria-pressed={normalized === accent}
          title={name}
          style={{ '--swatch': accent } as CSSProperties}
          onClick={() => onChange(accent)}
        />
      ))}
      <label className="ui-color-picker__custom" title="Custom accent colour">
        <input
          type="color"
          aria-label="Custom accent colour"
          value={normalized}
          onChange={(event) => onChange(event.target.value.toUpperCase())}
        />
      </label>
    </div>
  );
}
