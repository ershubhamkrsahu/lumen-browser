import { BrowserShell } from '../src/App';
import { MockBridge } from '../src/mockBridge';

export default { name: 'Browser shell — dark vertical', component: () => <BrowserShell bridge={new MockBridge()} /> };
