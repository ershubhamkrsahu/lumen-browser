import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { BrowserShell } from './App';
import { createBridge } from './bridge';

createRoot(document.getElementById('root')!).render(<StrictMode><BrowserShell bridge={createBridge()} /></StrictMode>);
