import { Accessibility, Hand, Home, Keyboard, LayoutPanelLeft, Palette, PanelLeftClose, RotateCw, ShieldCheck, SlidersHorizontal, Upload } from 'lucide-react';

export const themeOptions = [
  { value: 'system', label: 'System' },
  { value: 'light', label: 'Light' },
  { value: 'dark', label: 'Dark' },
] as const;

export const densityOptions = [
  { value: 'comfortable', label: 'Comfortable' },
  { value: 'compact', label: 'Compact' },
] as const;

export const textSizeOptions = [
  { value: 'default', label: 'Default' },
  { value: 'large', label: 'Larger' },
] as const;

export const dataRangeOptions = [
  { value: 'hour', label: 'Last hour' },
  { value: 'day', label: 'Last day' },
  { value: 'week', label: 'Last week' },
  { value: 'month', label: 'Last month' },
  { value: 'all', label: 'All time' },
] as const;
export const keyboardShortcutRows = [
  ['focusAddress', 'Focus address bar', 'Ctrl+L'],
  ['commandPalette', 'Open command palette', 'Ctrl+K'],
  ['newTab', 'New tab', 'Ctrl+T'],
  ['closeTab', 'Close current tab', 'Ctrl+W'],
] as const;

export const homeDisplayOptions = [
  { value: 'hover', label: 'On hover' },
  { value: 'always', label: 'Always' },
  { value: 'off', label: 'Off' },
] as const;

export const layoutOptions = [
  { value: 'vertical', label: 'Sidebar' },
  { value: 'compact', label: 'Compact' },
] as const;

export const sideOptions = [
  { value: 'left', label: 'Left' },
  { value: 'right', label: 'Right' },
] as const;
export const startupOptions = [
  { value: 'restore', label: 'Previous tabs' },
  { value: 'home', label: 'Home page' },
] as const;


export const builtInWallpapers = [
  { value: 'preset:nordic-mist.jpg', label: 'Nordic Mist', src: 'wallpapers/nordic-mist.jpg' },
  { value: 'preset:liquid-prism.jpg', label: 'Liquid Prism', src: 'wallpapers/liquid-prism.jpg' },
  { value: 'preset:warm-dunes.jpg', label: 'Warm Dunes', src: 'wallpapers/warm-dunes.jpg' },
  { value: 'preset:alpine-lake.jpg', label: 'Alpine Lake', src: 'wallpapers/alpine-lake.jpg' },
] as const;

export const textSizeSteps = [
  { value: 'small', label: 'Small' },
  { value: 'default', label: 'Default' },
  { value: 'large', label: 'Large' },
  { value: 'xlarge', label: 'Largest' },
] as const;

export const settingsSections = [
  { id: 'appearance', label: 'Appearance', icon: Palette, keywords: 'theme accent colour density text size blur transparency rounded' },
  { id: 'home-page', label: 'Home Page', icon: Home, keywords: 'wallpaper favourites history' },
  { id: 'startup', label: 'Startup', icon: RotateCw, keywords: 'restore session tabs named startup' },
  { id: 'tabs', label: 'Tabs', icon: LayoutPanelLeft, keywords: 'layout pinned group recently closed side' },
  { id: 'sidebar', label: 'Sidebar', icon: PanelLeftClose, keywords: 'sidebar minimal width collapse hover address' },
  { id: 'privacy', label: 'Privacy & Security', icon: ShieldCheck, keywords: 'tracking protection camera microphone location notifications cookies clear data' },
  { id: 'keyboard', label: 'Keyboard', icon: Keyboard, keywords: 'shortcut focus address palette new tab close' },
  { id: 'gestures', label: 'Gestures', icon: Hand, keywords: 'swipe trackpad drag back forward reload new tab close' },
  { id: 'import-export', label: 'Import & Export', icon: Upload, keywords: 'import export settings bookmarks json html' },
  { id: 'accessibility', label: 'Accessibility', icon: Accessibility, keywords: 'motion contrast focus keyboard' },
] as const;

export type SettingsSectionId = (typeof settingsSections)[number]['id'];


export const settingsSearchEntries: { section: SettingsSectionId; label: string; hint: string }[] = [
  { section: 'appearance', label: 'Theme', hint: 'System, light or dark' },
  { section: 'appearance', label: 'Accent colour', hint: 'Focus, selection and active controls' },
  { section: 'appearance', label: 'Density', hint: 'Comfortable or compact' },
  { section: 'appearance', label: 'Text size', hint: 'Interface type scale' },
  { section: 'appearance', label: 'Translucent Lumen', hint: 'Glass surfaces and blur' },
  { section: 'appearance', label: 'Rounded corners', hint: 'Window corner radius' },
  { section: 'home-page', label: 'Favourites', hint: 'Home page bookmarks' },
  { section: 'home-page', label: 'History on the home page', hint: 'Recent pages' },
  { section: 'home-page', label: 'Wallpaper', hint: 'Presets or your own image' },
  { section: 'startup', label: 'When Lumen starts', hint: 'Restore tabs or open the home page' },
  { section: 'startup', label: 'Named sessions', hint: 'Save, restore or delete a session' },
  { section: 'tabs', label: 'Tab layout', hint: 'Sidebar or compact' },
  { section: 'tabs', label: 'Recently closed tabs', hint: 'Reopen the last closed tab' },
  { section: 'tabs', label: 'Sidebar position', hint: 'Left or right' },
  { section: 'sidebar', label: 'Minimal Lumen', hint: 'Hide chrome until you hover' },
  { section: 'sidebar', label: 'Sidebar width', hint: 'Expanded and collapsed widths' },
  { section: 'privacy', label: 'Tracking protection', hint: 'Block eligible trackers' },
  { section: 'privacy', label: 'Site permissions', hint: 'Camera, microphone, location, notifications' },
  { section: 'privacy', label: 'Clear browsing data', hint: 'History, cookies and caches' },
  { section: 'keyboard', label: 'Keyboard shortcuts', hint: 'Record new key combinations' },
  { section: 'gestures', label: 'Gestures', hint: 'Trackpad swipes and right-button drags' },
  { section: 'import-export', label: 'Import settings', hint: 'Move a Lumen profile' },
  { section: 'import-export', label: 'Bookmarks', hint: 'Import or export JSON and HTML' },
  { section: 'accessibility', label: 'Reduce interface motion', hint: 'Limit transitions' },
  { section: 'accessibility', label: 'Increase interface contrast', hint: 'Stronger boundaries' },
  { section: 'accessibility', label: 'Clear keyboard focus', hint: 'Stronger focus rings' },
];
