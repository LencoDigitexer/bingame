/**
 * @license
 * SPDX-License-Identifier: Apache-2.0
 */

import { useState } from 'react';
import { Code2, Gamepad2 } from 'lucide-react';
import { BinaryGame } from './components/BinaryGame';
import { RustCodePanel } from './components/RustCodePanel';

type ViewMode = 'game' | 'rust';

export default function App() {
  const [view, setView] = useState<ViewMode>('game');

  return (
    <div className="min-h-screen bg-neutral-950 text-white flex flex-col items-center justify-center p-4 gap-4">
      <div className="inline-flex rounded-lg border border-neutral-800 bg-neutral-900 p-1">
        <button
          type="button"
          onClick={() => setView('game')}
          className={`inline-flex items-center gap-2 rounded-md px-3.5 py-1.5 text-xs font-semibold transition-colors cursor-pointer ${
            view === 'game'
              ? 'bg-sky-600 text-white shadow'
              : 'text-neutral-300 hover:text-white'
          }`}
        >
          <Gamepad2 className="h-3.5 w-3.5" />
          <span>Игра</span>
        </button>
        <button
          type="button"
          onClick={() => setView('rust')}
          className={`inline-flex items-center gap-2 rounded-md px-3.5 py-1.5 text-xs font-semibold transition-colors cursor-pointer ${
            view === 'rust'
              ? 'bg-sky-600 text-white shadow'
              : 'text-neutral-300 hover:text-white'
          }`}
        >
          <Code2 className="h-3.5 w-3.5" />
          <span>Rust-код и установка</span>
        </button>
      </div>

      {view === 'game' ? <BinaryGame /> : <RustCodePanel />}
    </div>
  );
}
