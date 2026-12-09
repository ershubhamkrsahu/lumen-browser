import { BrowserShell } from '../src/App';
import { MockBridge } from '../src/mockBridge';

export default {
  name: 'Browser shell — injected mock bridge',
  component: () => <BrowserShell bridge={new MockBridge()} />,
};
