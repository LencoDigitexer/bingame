import React, { useCallback, useEffect, useMemo, useRef, useState } from 'react';

const BIT_WEIGHTS = [128, 64, 32, 16, 8, 4, 2, 1] as const;
const MAX_ROWS = 6;
const POINTS_PER_ROW = 20;
const ROWS_PER_LEVEL = 10;

interface BitRow {
  id: number;
  target: number;
  bits: boolean[];
  solved: boolean;
}

function computeValue(bits: boolean[]): number {
  return bits.reduce((acc, isOne, idx) => (isOne ? acc + BIT_WEIGHTS[idx] : acc), 0);
}

function randomWithPopcount(count: number): number {
  const positions = [0, 1, 2, 3, 4, 5, 6, 7];
  for (let i = positions.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [positions[i], positions[j]] = [positions[j], positions[i]];
  }
  let val = 0;
  for (let i = 0; i < Math.min(Math.max(count, 1), 8); i++) {
    val |= 1 << positions[i];
  }
  return val;
}

function generateTarget(level: number, lastTarget: number | null): number {
  const powers = [1, 2, 4, 8, 16, 32, 64, 128];
  const easyTwoBit = [
    3, 5, 6, 9, 10, 12, 17, 18, 20, 24, 33, 34, 36, 40, 48, 65, 66, 68, 72, 80, 96, 129, 130, 132,
    136, 144, 160, 192,
  ];

  let candidate = 1;
  for (let attempt = 0; attempt < 16; attempt++) {
    if (level === 0) {
      candidate =
        Math.random() < 0.75
          ? powers[Math.floor(Math.random() * powers.length)]
          : easyTwoBit[Math.floor(Math.random() * easyTwoBit.length)];
    } else if (level === 1) {
      candidate =
        Math.random() < 0.35
          ? powers[Math.floor(Math.random() * powers.length)]
          : easyTwoBit[Math.floor(Math.random() * easyTwoBit.length)];
    } else if (level === 2) {
      candidate = randomWithPopcount(Math.random() < 0.5 ? 2 : 3);
    } else if (level === 3) {
      candidate = randomWithPopcount(2 + Math.floor(Math.random() * 4));
    } else {
      candidate = 1 + Math.floor(Math.random() * 255);
    }

    if (candidate !== lastTarget && candidate !== 0) {
      break;
    }
  }
  return candidate;
}

function getSpawnIntervalMs(level: number): number {
  if (level === 0) return 6500;
  if (level === 1) return 5800;
  if (level === 2) return 5000;
  if (level === 3) return 4300;
  return Math.max(2000, 4300 - (level - 3) * 400);
}

interface MatrixDigit {
  char: '0' | '1';
  opacity: number;
}

export function BinaryGame() {
  const nextIdRef = useRef(1);
  const lastTargetRef = useRef<number | null>(null);

  const createInitialRows = (): BitRow[] => {
    const initial: BitRow[] = [];
    for (let i = 0; i < 3; i++) {
      const target = generateTarget(0, lastTargetRef.current);
      lastTargetRef.current = target;
      initial.push({
        id: nextIdRef.current++,
        target,
        bits: Array(8).fill(false),
        solved: false,
      });
    }
    return initial;
  };

  const [rows, setRows] = useState<BitRow[]>(() => createInitialRows());
  const [score, setScore] = useState(0);
  const [bestScore, setBestScore] = useState(0);
  const [solvedCount, setSolvedCount] = useState(0);
  const [paused, setPaused] = useState(false);
  const [showHelp, setShowHelp] = useState(false);
  const [gameOver, setGameOver] = useState(false);

  const level = Math.floor(solvedCount / ROWS_PER_LEVEL);

  const matrixSeed = useMemo<MatrixDigit[]>(() => {
    const list: MatrixDigit[] = [];
    for (let i = 0; i < 42 * 16; i++) {
      list.push({
        char: Math.random() > 0.5 ? '1' : '0',
        opacity: 0.14 + Math.random() * 0.28,
      });
    }
    return list;
  }, []);

  const [matrixCells, setMatrixCells] = useState<MatrixDigit[]>(matrixSeed);

  useEffect(() => {
    const timer = window.setInterval(() => {
      setMatrixCells((prev) =>
        prev.map((cell) =>
          Math.random() < 0.04
            ? {
                char: cell.char === '0' ? '1' : '0',
                opacity: 0.14 + Math.random() * 0.3,
              }
            : cell,
        ),
      );
    }, 360);
    return () => window.clearInterval(timer);
  }, []);

  const scheduledRemovalRef = useRef<Set<number>>(new Set());

  const resetGame = useCallback(() => {
    nextIdRef.current = 1;
    lastTargetRef.current = null;
    scheduledRemovalRef.current.clear();
    setRows(createInitialRows());
    setScore(0);
    setSolvedCount(0);
    setPaused(false);
    setShowHelp(false);
    setGameOver(false);
  }, []);

  const spawnRow = useCallback(() => {
    setRows((prev) => {
      if (prev.length >= MAX_ROWS) {
        setGameOver(true);
        return prev;
      }
      const target = generateTarget(level, lastTargetRef.current);
      lastTargetRef.current = target;
      return [
        ...prev,
        {
          id: nextIdRef.current++,
          target,
          bits: Array(8).fill(false),
          solved: false,
        },
      ];
    });
  }, [level]);

  useEffect(() => {
    if (paused || showHelp || gameOver) return;
    const interval = window.setInterval(spawnRow, getSpawnIntervalMs(level));
    return () => window.clearInterval(interval);
  }, [level, paused, showHelp, gameOver, spawnRow]);

  useEffect(() => {
    if (score > bestScore) {
      setBestScore(score);
    }
  }, [score, bestScore]);

  useEffect(() => {
    for (const row of rows) {
      if (row.solved && !scheduledRemovalRef.current.has(row.id)) {
        scheduledRemovalRef.current.add(row.id);
        const rowId = row.id;
        window.setTimeout(() => {
          scheduledRemovalRef.current.delete(rowId);
          setRows((prev) => prev.filter((r) => r.id !== rowId));
          setSolvedCount((c) => c + 1);
          setScore((s) => s + POINTS_PER_ROW);
        }, 170);
      }
    }
  }, [rows]);

  const toggleBit = useCallback(
    (rowId: number, bitIndex: number) => {
      if (paused || showHelp || gameOver) return;

      setRows((prev) =>
        prev.map((row) => {
          if (row.id !== rowId || row.solved) return row;
          const nextBits = [...row.bits];
          nextBits[bitIndex] = !nextBits[bitIndex];
          const val = computeValue(nextBits);
          return {
            ...row,
            bits: nextBits,
            solved: val === row.target,
          };
        }),
      );
    },
    [paused, showHelp, gameOver],
  );

  // Keyboard shortcuts: 1..8 toggle bits on the bottom row, P/Esc pause, R reset
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) {
        return;
      }
      if (e.key >= '1' && e.key <= '8') {
        const bitIdx = Number(e.key) - 1;
        setRows((prev) => {
          const bottom = prev.find((r) => !r.solved);
          if (!bottom) return prev;
          return prev.map((row) => {
            if (row.id !== bottom.id) return row;
            const nextBits = [...row.bits];
            nextBits[bitIdx] = !nextBits[bitIdx];
            return {
              ...row,
              bits: nextBits,
              solved: computeValue(nextBits) === row.target,
            };
          });
        });
      } else if (e.key === 'p' || e.key === 'P' || e.key === 'Escape') {
        if (showHelp) {
          setShowHelp(false);
        } else if (!gameOver) {
          setPaused((p) => !p);
        }
      } else if (e.key === 'r' || e.key === 'R') {
        resetGame();
      } else if (e.key === 'F1') {
        e.preventDefault();
        setShowHelp((h) => !h);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [gameOver, resetGame, showHelp]);

  // Display rows stacked from bottom to top (index 0 at bottom)
  const displayRows = [...rows].reverse();

  return (
    <div className="w-full max-w-[404px] select-none rounded-t-md border border-neutral-500/70 bg-black shadow-[0_24px_60px_rgba(0,0,0,0.85)] overflow-hidden font-sans">
      {/* Classic Window Title Bar */}
      <div className="flex items-center justify-between bg-gradient-to-b from-[#2b58b8] via-[#1c449b] to-[#14337a] px-2 py-1 text-white border-b border-[#0d2254]">
        <div className="flex items-center gap-1.5 min-w-0">
          <img
            src={`${import.meta.env.BASE_URL}assets/aistudio/image_b3b8701c.png`}
            alt="Binary Game Icon"
            className="h-4 w-4 rounded-[2px] shrink-0"
          />
          <span className="truncate text-[12px] font-bold tracking-tight drop-shadow-[0_1px_1px_rgba(0,0,0,0.8)]">
            Binary Game. Версия 1.0.1.35
          </span>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => !gameOver && setPaused((p) => !p)}
            title="Пауза (P)"
            className="h-4 w-4 rounded-[2px] border border-white/40 bg-gradient-to-b from-blue-400/30 to-blue-900/60 text-[10px] leading-none hover:brightness-125 flex items-center justify-center"
          >
            _
          </button>
          <button
            type="button"
            onClick={resetGame}
            title="Новая игра (R)"
            className="h-4 w-4 rounded-[2px] border border-white/40 bg-gradient-to-b from-red-400 to-red-700 text-[10px] font-bold leading-none hover:brightness-110 flex items-center justify-center"
          >
            ×
          </button>
        </div>
      </div>

      {/* Top HUD Bar */}
      <div className="flex items-center justify-between bg-black px-2.5 py-1.5">
        <div className="flex items-center gap-5">
          <span className="text-[20px] font-bold leading-none text-[#9CEBFF]">
            Уровень: {level}
          </span>
          <div className="flex items-center gap-1.5">
            <span className="inline-flex h-[19px] w-[19px] items-center justify-center rounded-full bg-neutral-100 border border-neutral-400 shadow-inner">
              <svg viewBox="0 0 24 24" className="h-3.5 w-3.5 fill-amber-400 stroke-amber-700" strokeWidth="1.5">
                <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" />
              </svg>
            </span>
            <span className="text-[20px] font-bold leading-none text-[#9CEBFF]">
              Счёт: {score}
            </span>
          </div>
        </div>

        <button
          type="button"
          onClick={() => setShowHelp((h) => !h)}
          title="Справка (F1)"
          className="h-[22px] w-[22px] rounded-full border border-blue-200/80 bg-gradient-to-b from-blue-500 to-blue-900 text-[13px] font-bold text-white shadow hover:brightness-125 flex items-center justify-center cursor-pointer"
        >
          ?
        </button>
      </div>

      {/* Powers of 2 Top Strip */}
      <div className="grid grid-cols-[50px_repeat(8,1fr)_44px] border-y border-neutral-500 bg-black text-white">
        <div className="border-r border-neutral-500" />
        {[7, 6, 5, 4, 3, 2, 1, 0].map((exp) => (
          <div
            key={exp}
            className="flex items-center justify-center border-r border-neutral-500 py-1 text-[16px] font-bold leading-none"
          >
            2<sup className="text-[10px] ml-[1px] -top-1.5">{exp}</sup>
          </div>
        ))}
        <div />
      </div>

      {/* Playfield with Matrix Background */}
      <div className="relative h-[268px] bg-black overflow-hidden flex flex-col justify-end pb-1">
        {/* Matrix background digits */}
        <div
          aria-hidden="true"
          className="pointer-events-none absolute inset-0 grid grid-cols-[repeat(42,minmax(0,1fr))] grid-rows-[repeat(16,minmax(0,1fr))] font-mono text-[8.5px] leading-none text-sky-500"
        >
          {matrixCells.map((cell, idx) => (
            <span
              key={idx}
              className="flex items-center justify-center"
              style={{ opacity: cell.opacity }}
            >
              {cell.char}
            </span>
          ))}
        </div>

        {/* Stacked Bit Rows */}
        <div className="relative z-10 flex flex-col gap-[2px]">
          {displayRows.map((row) => {
            const firstOne = row.bits.findIndex(Boolean);
            const currentVal = computeValue(row.bits);

            return (
              <div
                key={row.id}
                className="grid grid-cols-[50px_repeat(8,1fr)_44px] items-center h-[41px]"
              >
                {/* Target Decimal (left) */}
                <div
                  className={`pr-1.5 text-right text-[18px] font-bold leading-none ${
                    row.solved ? 'text-emerald-300' : 'text-white'
                  }`}
                >
                  {row.target}
                </div>

                {/* 8 Bit Buttons */}
                {row.bits.map((isOne, bitIdx) => {
                  const isSignificantZero =
                    !isOne && firstOne !== -1 && bitIdx > firstOne;

                  let tileClasses =
                    'bg-gradient-to-b from-[#7a7a7a] via-[#636363] to-[#4f4f4f] border-[#3d3d3d] text-[#d4d4d4]';
                  if (row.solved) {
                    tileClasses =
                      'bg-gradient-to-b from-emerald-300 via-emerald-400 to-emerald-500 border-emerald-600 text-black';
                  } else if (isOne) {
                    tileClasses =
                      'bg-gradient-to-b from-[#ffd454] via-[#ffaa0a] to-[#eb8c00] border-[#b86b00] text-black';
                  } else if (isSignificantZero) {
                    tileClasses =
                      'bg-gradient-to-b from-[#139ec2] via-[#007b9c] to-[#005e78] border-[#004459] text-white';
                  }

                  return (
                    <div key={bitIdx} className="px-[1.5px] h-full py-[1px]">
                      <button
                        type="button"
                        onClick={() => toggleBit(row.id, bitIdx)}
                        className={`relative w-full h-full rounded-[5px] border font-bold text-[20px] leading-none flex items-center justify-center shadow-sm transition-transform active:scale-95 hover:brightness-110 cursor-pointer ${tileClasses}`}
                      >
                        <span className="pointer-events-none absolute inset-x-[1px] top-[1px] h-[40%] rounded-t-[4px] bg-white/20" />
                        <span className="relative">{isOne ? '1' : '0'}</span>
                      </button>
                    </div>
                  );
                })}

                {/* Current Value (right, hidden when 0) */}
                <div
                  className={`pl-1.5 text-left text-[17px] font-semibold leading-none ${
                    row.solved ? 'text-emerald-300' : 'text-neutral-400'
                  }`}
                >
                  {currentVal > 0 ? currentVal : ''}
                </div>
              </div>
            );
          })}
        </div>

        {/* Help Modal Overlay */}
        {showHelp && (
          <div className="absolute inset-0 z-20 flex items-center justify-center bg-black/85 p-3">
            <div className="w-full rounded-lg border border-sky-400/70 bg-[#0e1622] p-3.5 text-left shadow-xl">
              <h3 className="text-center text-[15px] font-bold text-[#9CEBFF] mb-2">
                Binary Game — Правила игры
              </h3>
              <ul className="space-y-1 text-[12px] text-slate-200 leading-snug">
                <li>• Слева от цепочки указано десятичное число.</li>
                <li>• Щёлкайте по битам (или клавиши 1–8), чтобы набрать его в двоичном коде.</li>
                <li>• Справа показывается сумма набранных битов.</li>
                <li>• При совпадении цепочка исчезает (+20 очков).</li>
                <li>• Серые 0 — незначащие нули, синие 0 — значащие.</li>
                <li>• Каждые 10 строк уровень растёт. P — пауза, R — сброс.</li>
              </ul>
              <div className="mt-3 flex justify-center gap-2">
                <button
                  type="button"
                  onClick={() => setShowHelp(false)}
                  className="rounded bg-sky-600 px-3 py-1 text-[12px] font-semibold text-white hover:bg-sky-500 cursor-pointer"
                >
                  Продолжить
                </button>
                <button
                  type="button"
                  onClick={resetGame}
                  className="rounded bg-amber-600 px-3 py-1 text-[12px] font-semibold text-white hover:bg-amber-500 cursor-pointer"
                >
                  Новая игра
                </button>
              </div>
            </div>
          </div>
        )}

        {/* Pause Overlay */}
        {paused && !showHelp && !gameOver && (
          <div className="absolute inset-0 z-20 flex flex-col items-center justify-center gap-3 bg-black/80">
            <div className="text-[22px] font-bold text-[#9CEBFF]">Пауза</div>
            <button
              type="button"
              onClick={() => setPaused(false)}
              className="rounded bg-sky-600 px-4 py-1.5 text-[13px] font-semibold text-white hover:bg-sky-500 cursor-pointer"
            >
              Продолжить
            </button>
          </div>
        )}

        {/* Game Over Overlay */}
        {gameOver && (
          <div className="absolute inset-0 z-20 flex items-center justify-center bg-black/85 p-4">
            <div className="w-[260px] rounded-lg border border-amber-500 bg-[#14121c] p-4 text-center shadow-xl">
              <div className="text-[19px] font-bold text-amber-400">Игра окончена!</div>
              <div className="mt-2 text-[13px] text-white">
                Счёт: <span className="font-bold">{score}</span> • Уровень:{' '}
                <span className="font-bold">{level}</span>
              </div>
              <div className="mt-1 text-[12px] text-[#9CEBFF]">
                Решено строк: {solvedCount} • Рекорд: {bestScore}
              </div>
              <button
                type="button"
                onClick={resetGame}
                className="mt-3.5 rounded bg-amber-600 px-4 py-1.5 text-[13px] font-semibold text-white hover:bg-amber-500 cursor-pointer"
              >
                Играть снова
              </button>
            </div>
          </div>
        )}
      </div>

      {/* Bottom Weights Strip */}
      <div className="grid grid-cols-[50px_repeat(8,1fr)_44px] border-y border-neutral-500 bg-black text-white">
        <div className="border-r border-neutral-500" />
        {[7, 6, 5, 4, 3, 2, 1, 0].map((exp, idx) => (
          <div
            key={exp}
            className="flex flex-col items-center justify-center border-r border-neutral-500 py-1 leading-tight"
          >
            <span className="text-[15px] font-bold">
              2<sup className="text-[9.5px] ml-[1px] -top-1">{exp}</sup>
            </span>
            <span className="text-[12px] font-semibold text-neutral-400">
              {BIT_WEIGHTS[idx]}
            </span>
          </div>
        ))}
        <div />
      </div>

      {/* Footer Attribution */}
      <div className="flex items-center justify-between bg-black px-2 py-1 text-[10.5px] text-neutral-400">
        <span>© Константин Поляков, 2017</span>
        <a
          href="http://kpolyakov.spb.ru"
          target="_blank"
          rel="noreferrer"
          className="underline hover:text-[#9CEBFF]"
        >
          http://kpolyakov.spb.ru
        </a>
      </div>
    </div>
  );
}
