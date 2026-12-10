import { forwardRef } from 'react';
import type { ButtonHTMLAttributes, ReactNode } from 'react';

type IconButtonProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'aria-label' | 'title'> & {
  label: string;
  title?: string;
  variant?: 'ghost' | 'toolbar' | 'danger';
  size?: 'sm' | 'md' | 'lg';
  active?: boolean;
  children: ReactNode;
};

export const IconButton = forwardRef<HTMLButtonElement, IconButtonProps>(function IconButton(
  {
    label,
    title,
    variant = 'ghost',
    size = 'md',
    active = false,
    className = '',
    type = 'button',
    children,
    ...rest
  },
  ref,
) {
  return (
    <button
      {...rest}
      ref={ref}
      type={type}
      aria-label={label}
      title={title ?? label}
      aria-pressed={rest['aria-pressed'] ?? (active || undefined)}
      className={[
        'ui-icon-button',
        `ui-size-${size}`,
        `ui-variant-${variant}`,
        active ? 'ui-active' : '',
        className,
      ]
        .filter(Boolean)
        .join(' ')}
    >
      {children}
    </button>
  );
});
