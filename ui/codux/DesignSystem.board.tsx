import { useState } from 'react';
import type { CSSProperties } from 'react';
import {
  Button,
  ColorPicker,
  IconButton,
  ListRow,
  MenuItem,
  MenuLabel,
  Popover,
  SegmentedControl,
  SettingsRow,
  Slider,
  Switch,
  TextField,
} from '../src/ui';
import { Copy, Globe2, Plus, Search, X } from 'lucide-react';
import '../src/ui/tokens.css';
import '../src/ui/ui.css';

function Showcase() {
  const [on, setOn] = useState(true);
  const [off, setOff] = useState(false);
  const [theme, setTheme] = useState<'system' | 'light' | 'dark'>('system');
  const [density, setDensity] = useState<'comfortable' | 'compact'>('comfortable');
  const [accent, setAccent] = useState('#6366F1');
  const [width, setWidth] = useState(240);
  const [selected, setSelected] = useState('github');

  return (
    <div className="density-comfortable" style={{ padding: 28, minHeight: '100vh', background: 'var(--bg-shell)' }}>
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(300px, 1fr))', gap: 28, maxWidth: 980 }}>
        <section>
          <h3>Buttons</h3>
          <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
            <Button variant="primary"><Plus size={14} /> Primary</Button>
            <Button variant="secondary">Secondary</Button>
            <Button variant="ghost">Ghost</Button>
            <Button variant="secondary" disabled>Disabled</Button>
          </div>
          <div style={{ display: 'flex', gap: 6, marginTop: 16 }}>
            <IconButton label="Search"><Search size={16} /></IconButton>
            <IconButton label="Copy" variant="toolbar"><Copy size={16} /></IconButton>
            <IconButton label="Close" variant="danger"><X size={16} /></IconButton>
            <IconButton label="Disabled" disabled><Plus size={16} /></IconButton>
            <IconButton label="Active" active><Globe2 size={16} /></IconButton>
          </div>
        </section>

        <section>
          <h3>Switches</h3>
          <SettingsRow label="On" description="Immediately applied preference.">
            <Switch checked={on} onChange={setOn} label="On" />
          </SettingsRow>
          <SettingsRow label="Off">
            <Switch checked={off} onChange={setOff} label="Off" />
          </SettingsRow>
          <SettingsRow label="Disabled">
            <Switch checked={on} onChange={setOn} label="Disabled" disabled />
          </SettingsRow>
          <SettingsRow label="Error">
            <Switch checked={on} onChange={setOn} label="Error" invalid />
          </SettingsRow>
        </section>

        <section>
          <h3>Segmented controls</h3>
          <SettingsRow label="Theme" description="Small mutually exclusive choice.">
            <SegmentedControl label="Theme" value={theme} options={[
              { value: 'system', label: 'System' },
              { value: 'light', label: 'Light' },
              { value: 'dark', label: 'Dark' },
            ]} onChange={setTheme} />
          </SettingsRow>
          <SettingsRow label="Density">
            <SegmentedControl label="Density" value={density} options={[
              { value: 'comfortable', label: 'Comfortable' },
              { value: 'compact', label: 'Compact' },
            ]} onChange={setDensity} />
          </SettingsRow>
          <SettingsRow label="Disabled">
            <SegmentedControl label="Disabled" value="light" options={[
              { value: 'light', label: 'Light' },
              { value: 'dark', label: 'Dark' },
            ]} onChange={() => undefined} disabled />
          </SettingsRow>
        </section>

        <section>
          <h3>Fields</h3>
          <TextField aria-label="Normal" placeholder="Search or enter address" leading={<Search size={15} />} />
          <div style={{ height: 8 }} />
          <TextField aria-label="Focused" autoFocus defaultValue="https://github.com" leading={<Search size={15} />} />
          <div style={{ height: 8 }} />
          <TextField aria-label="Error" invalid defaultValue="not a valid value" trailing={<X size={14} />} />
          <div style={{ height: 8 }} />
          <TextField aria-label="Disabled" disabled placeholder="Disabled" />
        </section>

        <section>
          <h3>List rows</h3>
          <ListRow icon={<Globe2 size={15} />} title="GitHub" subtitle="github.com" selected={selected === 'github'} onClick={() => setSelected('github')} />
          <ListRow icon={<Globe2 size={15} />} title="Docs" subtitle="docs.rs" selected={selected === 'docs'} onClick={() => setSelected('docs')} />
          <ListRow icon={<Globe2 size={15} />} title="Disabled" disabled />
        </section>

        <section>
          <h3>Slider and colour</h3>
          <SettingsRow label="Sidebar width">
            <Slider label="Sidebar width" min={180} max={360} step={10} value={width} onChange={setWidth} format={(value) => `${value}px`} />
          </SettingsRow>
          <SettingsRow label="Accent">
            <ColorPicker value={accent} onChange={setAccent} />
          </SettingsRow>
        </section>

        <section style={{ position: 'relative', minHeight: 190 }}>
          <h3>Menu and popover</h3>
          <Popover label="Example menu" style={{ position: 'relative' }}>
            <MenuLabel>Tab</MenuLabel>
            <MenuItem icon={<Plus size={14} />} shortcut="Ctrl T">New tab</MenuItem>
            <MenuItem icon={<X size={14} />} shortcut="Ctrl W">Close tab</MenuItem>
            <MenuItem disabled>Unavailable action</MenuItem>
          </Popover>
        </section>
      </div>
    </div>
  );
}

export default {
  name: 'Lumen design system — controls and states',
  component: () => (
    <div className="theme-dark" style={{ '--accent': '#6366F1' } as CSSProperties}>
      <Showcase />
    </div>
  ),
};
