import React, { useState } from 'react';
import { Check, Copy, Terminal } from 'lucide-react';
import rustMainCode from '../../src-rust/main.rs?raw';
import cargoTomlCode from '../../Cargo.toml?raw';
import buildRsCode from '../../build.rs?raw';
import installShCode from '../../install.sh?raw';
import installPs1Code from '../../install.ps1?raw';
import readmeCode from '../../README.md?raw';

type FileKey = 'main.rs' | 'Cargo.toml' | 'build.rs' | 'install.sh' | 'install.ps1' | 'README.md';

const FILES: { key: FileKey; label: string; content: string }[] = [
  { key: 'main.rs', label: 'src-rust/main.rs', content: rustMainCode },
  { key: 'Cargo.toml', label: 'Cargo.toml', content: cargoTomlCode },
  { key: 'build.rs', label: 'build.rs', content: buildRsCode },
  { key: 'install.sh', label: 'install.sh', content: installShCode },
  { key: 'install.ps1', label: 'install.ps1', content: installPs1Code },
  { key: 'README.md', label: 'README.md', content: readmeCode },
];

const ONE_LINERS = [
  {
    id: 'bash',
    title: 'Linux (готовый бинарник без Cargo)',
    command: 'curl -fsSL https://raw.githubusercontent.com/LencoDigitexer/bingame/main/install.sh | bash',
  },
  {
    id: 'ps',
    title: 'Windows (готовый .exe без Cargo)',
    command: 'irm https://raw.githubusercontent.com/LencoDigitexer/bingame/main/install.ps1 | iex',
  },
  {
    id: 'cargo',
    title: 'Сборка из исходников (Cargo)',
    command: 'cargo install --git https://github.com/LencoDigitexer/bingame.git --force && binary-game',
  },
];

export function RustCodePanel() {
  const [activeFile, setActiveFile] = useState<FileKey>('main.rs');
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const copyText = async (id: string, text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setCopiedId(id);
      window.setTimeout(() => setCopiedId((prev) => (prev === id ? null : prev)), 1800);
    } catch {
      // Clipboard API fallback ignored in restricted iframes
    }
  };

  const currentFile = FILES.find((f) => f.key === activeFile) ?? FILES[0];

  return (
    <div className="w-full max-w-4xl rounded-xl border border-neutral-800 bg-neutral-900/90 p-5 shadow-2xl">
      <div className="flex flex-wrap items-center justify-between gap-4 border-b border-neutral-800 pb-4">
        <div className="flex items-center gap-3">
          <img
            src={`${import.meta.env.BASE_URL}assets/aistudio/image_b3b8701c.png`}
            alt="Иконка Binary Game"
            className="h-10 w-10 rounded-lg border border-neutral-700"
          />
          <div>
            <h2 className="text-lg font-bold text-white">
              Binary Game — Нативное приложение на Rust
            </h2>
            <p className="text-xs text-neutral-400">
              eframe / egui • Встроенная иконка (assets/icon.png и assets/icon.ico)
            </p>
          </div>
        </div>
      </div>

      {/* One-command installers */}
      <div className="mt-4 grid gap-3 md:grid-cols-3">
        {ONE_LINERS.map((item) => (
          <div
            key={item.id}
            className="rounded-lg border border-neutral-800 bg-neutral-950/90 p-3 flex flex-col justify-between gap-2"
          >
            <div className="flex items-center gap-1.5 text-xs font-semibold text-[#9CEBFF]">
              <Terminal className="h-3.5 w-3.5 shrink-0" />
              <span>{item.title}</span>
            </div>
            <div className="flex items-center justify-between gap-2 rounded bg-black px-2.5 py-2 border border-neutral-800">
              <code className="text-[11px] font-mono text-amber-300 break-all">
                {item.command}
              </code>
              <button
                type="button"
                onClick={() => copyText(item.id, item.command)}
                className="shrink-0 rounded p-1 text-neutral-400 hover:bg-neutral-800 hover:text-white cursor-pointer"
                title="Копировать команду"
              >
                {copiedId === item.id ? (
                  <Check className="h-3.5 w-3.5 text-emerald-400" />
                ) : (
                  <Copy className="h-3.5 w-3.5" />
                )}
              </button>
            </div>
          </div>
        ))}
      </div>

      {/* Source code tabs */}
      <div className="mt-5">
        <div className="flex flex-wrap items-center justify-between gap-2 border-b border-neutral-800 pb-2">
          <div className="flex flex-wrap gap-1.5">
            {FILES.map((file) => (
              <button
                key={file.key}
                type="button"
                onClick={() => setActiveFile(file.key)}
                className={`rounded-md px-2.5 py-1 text-xs font-mono transition-colors cursor-pointer ${
                  activeFile === file.key
                    ? 'bg-sky-600 text-white'
                    : 'bg-neutral-800 text-neutral-300 hover:bg-neutral-700'
                }`}
              >
                {file.label}
              </button>
            ))}
          </div>

          <button
            type="button"
            onClick={() => copyText('file-' + currentFile.key, currentFile.content)}
            className="inline-flex items-center gap-1.5 rounded-md border border-neutral-700 bg-neutral-800 px-2.5 py-1 text-xs text-neutral-200 hover:bg-neutral-700 cursor-pointer"
          >
            {copiedId === 'file-' + currentFile.key ? (
              <>
                <Check className="h-3.5 w-3.5 text-emerald-400" />
                <span>Скопировано</span>
              </>
            ) : (
              <>
                <Copy className="h-3.5 w-3.5" />
                <span>Копировать файл</span>
              </>
            )}
          </button>
        </div>

        <pre className="mt-2 max-h-[380px] overflow-auto rounded-lg border border-neutral-800 bg-black p-3.5 text-[11.5px] leading-relaxed font-mono text-neutral-200">
          <code>{currentFile.content}</code>
        </pre>
      </div>
    </div>
  );
}
