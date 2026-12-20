import React, { useState, useRef } from 'react';
import { Copy, Check, Eye, Code, Columns, RefreshCw } from 'lucide-react';

interface MarkdownEditorProps {
  markdown: string;
  onChange: (newContent: string) => void;
  wordCount: number;
  syncScroll: boolean;
  onToggleSyncScroll: () => void;
  onScrollProgress?: (progress: number) => void;
  scrollRef?: React.RefObject<HTMLDivElement>;
}

export const MarkdownEditor: React.FC<MarkdownEditorProps> = ({
  markdown,
  onChange,
  wordCount,
  syncScroll,
  onToggleSyncScroll,
  onScrollProgress,
  scrollRef,
}) => {
  const [viewMode, setViewMode] = useState<'editor' | 'preview' | 'split'>('split');
  const [copied, setCopied] = useState(false);

  const containerRef = useRef<HTMLDivElement>(null);
  const internalScrollRef = scrollRef || containerRef;

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(markdown);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch (e) {
      console.error('Failed to copy text:', e);
    }
  };

  const handleScroll = (e: React.UIEvent<HTMLDivElement>) => {
    if (!syncScroll || !onScrollProgress) return;
    const target = e.currentTarget;
    const maxScroll = target.scrollHeight - target.clientHeight;
    if (maxScroll > 0) {
      const progress = target.scrollTop / maxScroll;
      onScrollProgress(progress);
    }
  };

  return (
    <div className="flex-1 flex flex-col h-full bg-slate-950 overflow-hidden">
      {/* Top Controls Bar */}
      <div className="flex items-center justify-between px-4 py-2.5 bg-slate-900 border-b border-slate-800 text-xs text-slate-300 select-none">
        <div className="flex items-center gap-2">
          <span className="font-semibold text-slate-200">Erzeugtes Markdown</span>
          <span className="text-slate-500">|</span>
          <span className="text-slate-400">{wordCount} Wörter</span>
        </div>

        {/* View Mode Buttons */}
        <div className="flex items-center gap-1 bg-slate-800 rounded-lg p-0.5 border border-slate-700">
          <button
            onClick={() => setViewMode('editor')}
            className={`flex items-center gap-1 px-2 py-1 rounded transition-colors ${
              viewMode === 'editor' ? 'bg-blue-600 text-white' : 'text-slate-400 hover:text-slate-200'
            }`}
            title="Nur Editor"
          >
            <Code className="w-3.5 h-3.5" />
            <span className="hidden sm:inline">Editor</span>
          </button>
          <button
            onClick={() => setViewMode('split')}
            className={`flex items-center gap-1 px-2 py-1 rounded transition-colors ${
              viewMode === 'split' ? 'bg-blue-600 text-white' : 'text-slate-400 hover:text-slate-200'
            }`}
            title="Split (Editor & Vorschau)"
          >
            <Columns className="w-3.5 h-3.5" />
            <span className="hidden sm:inline">Split</span>
          </button>
          <button
            onClick={() => setViewMode('preview')}
            className={`flex items-center gap-1 px-2 py-1 rounded transition-colors ${
              viewMode === 'preview' ? 'bg-blue-600 text-white' : 'text-slate-400 hover:text-slate-200'
            }`}
            title="Nur Vorschau"
          >
            <Eye className="w-3.5 h-3.5" />
            <span className="hidden sm:inline">Vorschau</span>
          </button>
        </div>

        {/* Action buttons */}
        <div className="flex items-center gap-2">
          <button
            onClick={onToggleSyncScroll}
            className={`flex items-center gap-1.5 px-2 py-1 rounded-lg border transition-colors ${
              syncScroll
                ? 'bg-blue-600/20 border-blue-500/40 text-blue-400'
                : 'bg-slate-800 border-slate-700 text-slate-400 hover:text-slate-300'
            }`}
            title="Sync-Scroll mit PDF an/aus"
          >
            <RefreshCw className={`w-3 h-3 ${syncScroll ? 'animate-spin' : ''}`} style={{ animationDuration: '6s' }} />
            <span>Sync-Scroll</span>
          </button>

          <button
            onClick={handleCopy}
            className="flex items-center gap-1 px-2.5 py-1 rounded-lg bg-slate-800 hover:bg-slate-700 border border-slate-700 text-slate-200 transition-colors"
          >
            {copied ? <Check className="w-3.5 h-3.5 text-emerald-400" /> : <Copy className="w-3.5 h-3.5" />}
            <span>{copied ? 'Kopiert!' : 'Kopieren'}</span>
          </button>
        </div>
      </div>

      {/* Editor / Preview Area */}
      <div
        ref={internalScrollRef}
        onScroll={handleScroll}
        className="flex-1 overflow-auto flex"
      >
        {/* Editor Area */}
        {(viewMode === 'editor' || viewMode === 'split') && (
          <div className={`h-full flex flex-col ${viewMode === 'split' ? 'w-1/2 border-r border-slate-800' : 'w-full'}`}>
            <textarea
              value={markdown}
              onChange={(e) => onChange(e.target.value)}
              className="w-full h-full p-6 bg-slate-950 font-mono text-xs text-slate-200 resize-none focus:outline-none leading-relaxed select-text selection:bg-blue-600 selection:text-white"
              placeholder="Markdown-Inhalt..."
              spellCheck={false}
            />
          </div>
        )}

        {/* Rendered Preview Area */}
        {(viewMode === 'preview' || viewMode === 'split') && (
          <div className={`h-full overflow-auto p-6 select-text ${viewMode === 'split' ? 'w-1/2 bg-slate-900/30' : 'w-full'}`}>
            <div className="max-w-none text-slate-200 text-sm leading-relaxed space-y-4 font-sans">
              {markdown.split('\n\n').map((paragraph, idx) => {
                const trimmed = paragraph.trim();
                if (trimmed.startsWith('# ')) {
                  return <h1 key={idx} className="text-2xl font-bold text-white border-b border-slate-800 pb-2 mt-4">{trimmed.replace('# ', '')}</h1>;
                } else if (trimmed.startsWith('## ')) {
                  return <h2 key={idx} className="text-xl font-bold text-white mt-4">{trimmed.replace('## ', '')}</h2>;
                } else if (trimmed.startsWith('### ')) {
                  return <h3 key={idx} className="text-lg font-semibold text-white mt-3">{trimmed.replace('### ', '')}</h3>;
                } else if (trimmed.startsWith('#### ')) {
                  return <h4 key={idx} className="text-base font-semibold text-blue-400 mt-2">{trimmed.replace('#### ', '')}</h4>;
                } else if (trimmed.startsWith('- ') || trimmed.startsWith('* ')) {
                  return (
                    <ul key={idx} className="list-disc list-inside space-y-1 pl-2 text-slate-300">
                      {trimmed.split('\n').map((li, lIdx) => (
                        <li key={lIdx}>{li.replace(/^[-*]\s+/, '')}</li>
                      ))}
                    </ul>
                  );
                } else if (/^\d+\.\s+/.test(trimmed)) {
                  return (
                    <ol key={idx} className="list-decimal list-inside space-y-1 pl-2 text-slate-300">
                      {trimmed.split('\n').map((li, lIdx) => (
                        <li key={lIdx}>{li.replace(/^\d+\.\s+/, '')}</li>
                      ))}
                    </ol>
                  );
                } else if (trimmed.startsWith('|')) {
                  // Render table
                  const rows = trimmed.split('\n').filter(r => !r.includes('---'));
                  return (
                    <div key={idx} className="overflow-x-auto my-3 border border-slate-800 rounded-lg">
                      <table className="min-w-full text-xs text-left">
                        <tbody>
                          {rows.map((r, rIdx) => {
                            const cells = r.split('|').map(c => c.trim()).filter((_, cIdx, arr) => cIdx > 0 && cIdx < arr.length - 1);
                            return (
                              <tr key={rIdx} className={rIdx === 0 ? 'bg-slate-800 font-semibold text-slate-200' : 'border-t border-slate-800/60 hover:bg-slate-800/30'}>
                                {cells.map((c, cIdx) => (
                                  <td key={cIdx} className="px-3 py-2 text-slate-300">{c}</td>
                                ))}
                              </tr>
                            );
                          })}
                        </tbody>
                      </table>
                    </div>
                  );
                } else if (trimmed.startsWith('```')) {
                  const lines = trimmed.split('\n');
                  const code = lines.slice(1, lines.length - 1).join('\n');
                  return (
                    <pre key={idx} className="bg-slate-900 border border-slate-800 p-4 rounded-xl font-mono text-xs overflow-x-auto text-blue-300">
                      <code>{code}</code>
                    </pre>
                  );
                }
                return <p key={idx} className="text-slate-300">{trimmed}</p>;
              })}
            </div>
          </div>
        )}
      </div>
    </div>
  );
};
