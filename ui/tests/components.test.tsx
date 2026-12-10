import { describe, expect, test } from 'bun:test';
import { renderToStaticMarkup } from 'react-dom/server';
import { ColorPicker } from '../src/ui/ColorPicker.tsx';
import { IconButton } from '../src/ui/IconButton.tsx';
import { ListRow } from '../src/ui/ListRow.tsx';
import { Picker } from '../src/ui/Picker.tsx';
import { SegmentedControl } from '../src/ui/SegmentedControl.tsx';
import { SettingsRow } from '../src/ui/SettingsRow.tsx';
import { Slider } from '../src/ui/Slider.tsx';
import { Stepper } from '../src/ui/Stepper.tsx';
import { Switch } from '../src/ui/Switch.tsx';
import { TextField } from '../src/ui/TextField.tsx';
import { contrastOn } from '../src/ui/color.ts';

const html = (node: Parameters<typeof renderToStaticMarkup>[0]) => renderToStaticMarkup(node);

describe('shared control semantics', () => {
  test('switch exposes a labelled binary state and disabled state', () => {
    const on = html(<Switch checked onChange={() => undefined} label="Hide address bar" />);
    expect(on).toContain('role="switch"');
    expect(on).toContain('aria-checked="true"');
    expect(on).toContain('aria-label="Hide address bar"');

    const off = html(<Switch checked={false} onChange={() => undefined} label="Memory saver" disabled />);
    expect(off).toContain('aria-checked="false"');
    expect(off).toContain('disabled');
  });

  test('segmented control uses radios, one tab stop and arrow-key grouping', () => {
    const markup = html(
      <SegmentedControl
        label="Theme"
        value="light"
        options={[
          { value: 'system', label: 'System' },
          { value: 'light', label: 'Light' },
          { value: 'dark', label: 'Dark', disabled: true },
        ]}
        onChange={() => undefined}
      />,
    );
    expect(markup).toContain('role="radiogroup"');
    expect(markup).toContain('aria-label="Theme"');
    expect(markup.match(/role="radio"/g)?.length).toBe(3);
    expect(markup.match(/tabindex="0"/g)?.length).toBe(1);
    expect(markup).toContain('aria-checked="true"');
    expect(markup).toContain('disabled');
  });

  test('settings rows connect their visible label to the control group', () => {
    const markup = html(
      <SettingsRow label="Density" description="Compact rows leave more room for the page.">
        <Switch checked={false} onChange={() => undefined} label="Density" />
      </SettingsRow>,
    );
    expect(markup).toContain('ui-settings-row__label');
    expect(markup).toContain('Compact rows leave more room for the page.');
    expect(markup).toContain('role="group"');
    expect(markup).toContain('aria-labelledby=');
  });

  test('text field, icon button, list row, slider and colour picker keep accessible contracts', () => {
    const field = html(<TextField aria-label="Address and search" invalid disabled placeholder="Search" />);
    expect(field).toContain('aria-invalid="true"');
    expect(field).toContain('disabled');
    expect(field).toContain('ui-invalid');

    const icon = html(<IconButton label="Back"><span /></IconButton>);
    expect(icon).toContain('aria-label="Back"');
    expect(icon).toContain('title="Back"');

    const selected = html(<ListRow title="GitHub" selected />);
    expect(selected).toContain('aria-current="true"');
    expect(selected).toContain('ui-selected');

    const slider = html(<Slider label="Sidebar width" min={180} max={360} value={240} onChange={() => undefined} format={(value) => `${value}px`} />);
    expect(slider).toContain('aria-label="Sidebar width"');
    expect(slider).toContain('240px');

    const colour = html(<ColorPicker value="#10B981" onChange={() => undefined} />);
    expect(colour).toContain('aria-label="Custom accent colour"');
    expect(colour).toContain('aria-pressed="true"');
  });

  test('picker renders selected label with listbox trigger semantics', () => {
    const markup = html(
      <Picker
        label="Search engine"
        value="google"
        options={[
          { value: 'duckduckgo', label: 'DuckDuckGo' },
          { value: 'google', label: 'Google' },
        ]}
        onChange={() => undefined}
      />,
    );
    expect(markup).toContain('aria-haspopup="listbox"');
    expect(markup).toContain('aria-label="Search engine"');
    expect(markup).toContain('Google');
  });

  test('stepper formats value and enforces min/max button states', () => {
    const atMin = html(
      <Stepper label="Sidebar width" min={180} max={360} step={20} value={180} onChange={() => undefined} format={(v) => `${v}px`} />,
    );
    expect(atMin).toContain('role="group"');
    expect(atMin).toContain('180px');
    expect(atMin).toContain('aria-label="Decrease Sidebar width" disabled=""');

    const atMax = html(
      <Stepper label="Sidebar width" min={180} max={360} step={20} value={360} onChange={() => undefined} format={(v) => `${v}px`} />,
    );
    expect(atMax).toContain('360px');
    expect(atMax).toContain('aria-label="Increase Sidebar width" disabled=""');
  });

  test('custom accent foreground stays readable', () => {
    expect(contrastOn('#F59E0B')).toBe('#0B0C0E');
    expect(contrastOn('#6366F1')).toBe('#0B0C0E');
    expect(contrastOn('#10B981')).toBe('#0B0C0E');
    expect(contrastOn('#FFFFFF')).toBe('#0B0C0E');
    expect(contrastOn('not-a-colour')).toBe('#FFFFFF');
  });
});
