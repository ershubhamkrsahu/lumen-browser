import type { CSSProperties, ReactNode } from 'react';

type PopoverProps = {
  children: ReactNode;
  label: string;
  role?: 'menu' | 'dialog' | 'listbox';
  className?: string;
  style?: CSSProperties;
};

export function Popover({ children, label, role = 'menu', className = '', style }: PopoverProps) {
  return (
    <div
      className={['ui-popover', className].filter(Boolean).join(' ')}
      role={role}
      aria-label={label}
      style={style}
    >
      {children}
    </div>
  );
}

type MenuItemProps = {
  children: ReactNode;
  onSelect?: () => void;
  shortcut?: string;
  disabled?: boolean;
  icon?: ReactNode;
};

export function MenuItem({ children, onSelect, shortcut, disabled = false, icon }: MenuItemProps) {
  return (
    <button type="button" role="menuitem" className="ui-menu-item" disabled={disabled} onClick={onSelect}>
      {icon}
      <span>{children}</span>
      {shortcut ? <span className="ui-menu-item__shortcut">{shortcut}</span> : null}
    </button>
  );
}

export function MenuLabel({ children }: { children: ReactNode }) {
  return <div className="ui-menu-label">{children}</div>;
}
