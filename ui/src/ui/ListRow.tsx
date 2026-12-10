import type { ButtonHTMLAttributes, ReactNode } from 'react';

type ListRowProps = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'title'> & {
  icon?: ReactNode;
  title: ReactNode;
  subtitle?: ReactNode;
  meta?: ReactNode;
  trailing?: ReactNode;
  selected?: boolean;
};

/** Selectable rows for palettes, search results and compact menus. */
export function ListRow({
  icon,
  title,
  subtitle,
  meta,
  trailing,
  selected = false,
  className = '',
  type = 'button',
  children,
  ...rest
}: ListRowProps) {
  return (
    <button
      {...rest}
      type={type}
      aria-current={selected ? 'true' : undefined}
      className={['ui-list-row', selected ? 'ui-selected' : '', className].filter(Boolean).join(' ')}
    >
      {icon ? <span className="ui-list-row__icon">{icon}</span> : null}
      <span className="ui-list-row__text">
        <span className="ui-list-row__title">{title}</span>
        {subtitle ? <span className="ui-list-row__subtitle">{subtitle}</span> : null}
      </span>
      {children}
      {meta ? <span className="ui-list-row__meta">{meta}</span> : null}
      {trailing}
    </button>
  );
}
