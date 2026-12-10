type SliderProps = {
  value: number;
  min: number;
  max: number;
  step?: number;
  onChange: (value: number) => void;
  label: string;
  format?: (value: number) => string;
  disabled?: boolean;
};

/** Native range input; arrow/Home/End keyboard behaviour comes from the browser. */
export function Slider({
  value,
  min,
  max,
  step = 1,
  onChange,
  label,
  format = (next) => String(next),
  disabled = false,
}: SliderProps) {
  return (
    <span className="ui-slider">
      <input
        className="ui-slider__input"
        type="range"
        aria-label={label}
        min={min}
        max={max}
        step={step}
        value={value}
        disabled={disabled}
        onChange={(event) => onChange(Number(event.target.value))}
      />
      <output className="ui-slider__value">{format(value)}</output>
    </span>
  );
}
