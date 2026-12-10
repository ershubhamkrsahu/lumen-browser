import { useId } from 'react';
import type { ReactNode } from 'react';

type SettingsRowProps = {
  label: string;
  description?: string;
  children: ReactNode;
  stacked?: boolean;
};

/** Shared label/description/control row for settings surfaces. */
export function SettingsRow({ label, description, children, stacked = false }: SettingsRowProps) {
  const id = useId();
  return (
    <div className={['ui-settings-row', stacked ? 'ui-stacked' : ''].filter(Boolean).join(' ')}>
      <div className="ui-settings-row__text">
        <span className="ui-settings-row__label" id={id}>
          {label}
        </span>
        {description ? <p className="ui-settings-row__description">{description}</p> : null}
      </div>
      <div className="ui-settings-row__control" role="group" aria-labelledby={id}>
        {children}
      </div>
    </div>
  );
}
