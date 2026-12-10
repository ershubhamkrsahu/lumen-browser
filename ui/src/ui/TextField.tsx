import type { InputHTMLAttributes, ReactNode, Ref } from 'react';

type TextFieldProps = Omit<InputHTMLAttributes<HTMLInputElement>, 'size'> & {
  leading?: ReactNode;
  trailing?: ReactNode;
  inputRef?: Ref<HTMLInputElement>;
  invalid?: boolean;
  containerClassName?: string;
};

/** Shared text/search field. Focus, hover, invalid and disabled states live here. */
export function TextField({
  leading,
  trailing,
  inputRef,
  invalid = false,
  disabled = false,
  containerClassName = '',
  className = '',
  ...input
}: TextFieldProps) {
  return (
    <div
      className={[
        'ui-field',
        invalid ? 'ui-invalid' : '',
        disabled ? 'ui-disabled' : '',
        containerClassName,
      ]
        .filter(Boolean)
        .join(' ')}
    >
      {leading ? <span className="ui-field__leading">{leading}</span> : null}
      <input
        {...input}
        ref={inputRef}
        disabled={disabled}
        aria-invalid={invalid || undefined}
        className={['ui-field__input', className].filter(Boolean).join(' ')}
      />
      {trailing ? <span className="ui-field__trailing">{trailing}</span> : null}
    </div>
  );
}
