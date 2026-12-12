import { useState } from 'react';
import type { ReactNode } from 'react';
import type { BrowserState } from '../../types';
import { shellClasses, shellStyle } from '../browser/shellStyle';
import { textSizeSteps } from './settingsData';
import { Icon, TextField } from '../../ui';

export function SettingCard({ title, description, children }: { title: string; description?: string; children: ReactNode }) {
  return (
    <section className="setting-card">
      <header className="setting-card__head">
        <h2>{title}</h2>
        {description ? <p>{description}</p> : null}
      </header>
      <div className="setting-card__body">{children}</div>
    </section>
  );
}

export function TextSizeStepper({ value, onChange }: { value: BrowserState['textSize']; onChange: (value: string) => void }) {
  const index = Math.max(0, textSizeSteps.findIndex((step) => step.value === (value ?? 'default')));
  return (
    <div className="text-stepper">
      <input
        type="range"
        className="text-stepper__range"
        min={0}
        max={textSizeSteps.length - 1}
        step={1}
        value={index}
        aria-label="Text size"
        onChange={(event) => onChange(textSizeSteps[Number(event.target.value)].value)}
      />
      <div className="text-stepper__ticks">
        {textSizeSteps.map((step, stepIndex) => (
          <button
            key={step.value}
            type="button"
            className={`text-stepper__tick${stepIndex === index ? ' active' : ''}`}
            aria-pressed={stepIndex === index}
            onClick={() => onChange(step.value)}
          >
            {step.label}
          </button>
        ))}
      </div>
    </div>
  );
}

export function ShortcutRecorder({ label, value, onChange }: { label: string; value: string; onChange: (shortcut: string) => void }) {
  const [recording, setRecording] = useState(false);
  return <TextField
    aria-label={label}
    readOnly
    value={recording ? 'Press a shortcut' : value}
    onFocus={() => setRecording(true)}
    onBlur={() => setRecording(false)}
    onKeyDown={(event) => {
      event.preventDefault();
      event.stopPropagation();
      if (event.key === 'Escape') { setRecording(false); event.currentTarget.blur(); return; }
      if (!(event.ctrlKey || event.metaKey || event.altKey) || event.key.length !== 1) return;
      const parts = [event.ctrlKey || event.metaKey ? 'Ctrl' : '', event.altKey ? 'Alt' : '', event.shiftKey ? 'Shift' : '', event.key.toUpperCase()].filter(Boolean);
      onChange(parts.join('+'));
      setRecording(false);
      event.currentTarget.blur();
    }}
  />;
}

export function SettingsPreview({ state }: { state: BrowserState }) {
  return (
    <div className={shellClasses(state, 'settings-preview')} style={shellStyle(state)}>
      <div className="preview-window">
        <div className="preview-titlebar">
          <span className="preview-dot" />
          <span className="preview-dot" />
          <span className="preview-dot" />
          <span className="preview-title">Home — Lumen</span>
        </div>
        <div className="preview-body">
          <aside className="preview-rail" aria-hidden="true">
            <span className="preview-rail-item active" />
            <span className="preview-rail-item" />
            <span className="preview-rail-item" />
            <span className="preview-rail-item short" />
          </aside>
          <div className="preview-main">
            <div className="preview-chrome">
              <span className="preview-omnibox">Search or enter address</span>
              <span className="preview-chrome-dot" />
            </div>
            <div className="preview-page">
              <span className="preview-clock">09:41</span>
              <span className="preview-date">Friday, 11 December</span>
              <div className="preview-search">Where to next?</div>
              <div className="preview-tiles">
                <span /><span /><span />
              </div>
              <div className="preview-lines">
                <span /><span />
              </div>
            </div>
          </div>
        </div>
      </div>
      <dl className="preview-meta">
        <div><dt>Theme</dt><dd>{state.theme}</dd></div>
        <div><dt>Density</dt><dd>{state.density}</dd></div>
        <div><dt>Text</dt><dd>{state.textSize ?? 'default'}</dd></div>
      </dl>
    </div>
  );
}
