import React from 'react';
import { Loader2, CheckCircle2, AlertCircle, XCircle, FileText, ArrowRight } from 'lucide-react';
import { QueueItem } from '../types.ts';

interface QueueViewProps {
  queue: QueueItem[];
  onCancelItem: (id: string) => void;
  onCancelAll: () => void;
  onProceedToResults: () => void;
}

export const QueueView: React.FC<QueueViewProps> = ({
  queue,
  onCancelItem,
  onCancelAll,
  onProceedToResults,
}) => {
  const completedCount = queue.filter((i) => i.status === 'completed').length;
  const allFinished = queue.every((i) => ['completed', 'error', 'cancelled'].includes(i.status));

  return (
    <div className="flex-1 flex flex-col p-8 max-w-4xl mx-auto w-full">
      <div className="flex items-center justify-between mb-6 pb-4 border-b border-slate-800">
        <div>
          <h2 className="text-xl font-bold text-white flex items-center gap-2">
            Dokumentenverarbeitung
            <span className="text-sm font-normal text-slate-400">
              ({completedCount} von {queue.length} verarbeitet)
            </span>
          </h2>
          <p className="text-xs text-slate-400 mt-1">
            Asynchrone Extraktion und Strukturrekonstruktion läuft im Hintergrund.
          </p>
        </div>

        <div className="flex items-center gap-3">
          {!allFinished && (
            <button
              onClick={onCancelAll}
              className="px-3 py-1.5 rounded-lg text-xs font-medium bg-slate-800 hover:bg-slate-700 text-slate-300 border border-slate-700 transition-colors"
            >
              Abbrechen
            </button>
          )}

          {allFinished && completedCount > 0 && (
            <button
              onClick={onProceedToResults}
              className="flex items-center gap-1.5 px-4 py-2 rounded-xl text-xs font-medium bg-blue-600 hover:bg-blue-500 text-white transition-all shadow-lg shadow-blue-600/20 active:scale-95"
            >
              <span>Zur Vorschau</span>
              <ArrowRight className="w-3.5 h-3.5" />
            </button>
          )}

          {allFinished && completedCount === 0 && (
            <button
              onClick={onCancelAll}
              className="flex items-center gap-1.5 px-4 py-2 rounded-xl text-xs font-medium bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700 transition-all"
            >
              <span>Neuer Versuch</span>
            </button>
          )}
        </div>
      </div>

      {/* Queue Items List */}
      <div className="flex-1 overflow-y-auto space-y-3 pr-2">
        {queue.map((item) => {
          const isProcessing = item.status === 'processing';
          const isCompleted = item.status === 'completed';
          const isError = item.status === 'error';
          const isCancelled = item.status === 'cancelled';

          return (
            <div
              key={item.id}
              className={`p-4 rounded-xl border transition-all ${
                isProcessing
                  ? 'bg-blue-950/20 border-blue-500/40 shadow-lg shadow-blue-500/5'
                  : isError
                  ? 'bg-red-950/20 border-red-500/30'
                  : isCompleted
                  ? 'bg-slate-900/80 border-slate-800'
                  : 'bg-slate-900/40 border-slate-800/60 opacity-70'
              }`}
            >
              <div className="flex items-center justify-between gap-4 mb-2">
                <div className="flex items-center gap-3 min-w-0">
                  <div
                    className={`w-9 h-9 rounded-lg flex items-center justify-center shrink-0 ${
                      isProcessing
                        ? 'bg-blue-500/20 text-blue-400'
                        : isCompleted
                        ? 'bg-emerald-500/20 text-emerald-400'
                        : isError
                        ? 'bg-red-500/20 text-red-400'
                        : 'bg-slate-800 text-slate-400'
                    }`}
                  >
                    {isProcessing && <Loader2 className="w-4 h-4 animate-spin" />}
                    {isCompleted && <CheckCircle2 className="w-4 h-4" />}
                    {isError && <AlertCircle className="w-4 h-4" />}
                    {isCancelled && <XCircle className="w-4 h-4" />}
                    {item.status === 'pending' && <FileText className="w-4 h-4" />}
                  </div>

                  <div className="min-w-0">
                    <p className="text-sm font-medium text-slate-200 truncate">
                      {item.fileName}
                    </p>
                    <p className="text-xs text-slate-400">
                      {item.statusMessage || (isCompleted ? `${item.result?.wordCount} Wörter, ${item.result?.totalPages} Seiten` : 'In Warteschlange')}
                    </p>
                  </div>
                </div>

                <div className="flex items-center gap-3 shrink-0">
                  {item.result && (
                    <span className="text-xs px-2 py-0.5 rounded bg-emerald-500/10 text-emerald-400 font-mono border border-emerald-500/20">
                      {Math.round(item.result.fidelityRatio * 100)}% Treue
                    </span>
                  )}

                  {!['completed', 'error', 'cancelled'].includes(item.status) && (
                    <button
                      onClick={() => onCancelItem(item.id)}
                      className="text-slate-500 hover:text-slate-300 transition-colors p-1"
                      title="Abbrechen"
                    >
                      <XCircle className="w-4 h-4" />
                    </button>
                  )}
                </div>
              </div>

              {/* Progress bar */}
              <div className="w-full bg-slate-800 h-1.5 rounded-full overflow-hidden">
                <div
                  className={`h-full transition-all duration-300 rounded-full ${
                    isError
                      ? 'bg-red-500'
                      : isCompleted
                      ? 'bg-emerald-500'
                      : 'bg-blue-500'
                  }`}
                  style={{ width: `${item.progress}%` }}
                />
              </div>

              {/* Inline Error Details */}
              {isError && item.error && (
                <div className="mt-3 p-2.5 rounded-lg bg-red-900/30 border border-red-800/40 text-xs text-red-200">
                  <span className="font-semibold">Fehler: </span>
                  {item.error}
                </div>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
};
