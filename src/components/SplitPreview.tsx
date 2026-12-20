import React, { useState, useRef } from 'react';
import { Download, FileText, ArrowLeft, CheckCircle } from 'lucide-react';
import { ConversionResult } from '../types.ts';
import { PdfViewer } from './PdfViewer.tsx';
import { MarkdownEditor } from './MarkdownEditor.tsx';
import { ExportModal } from './ExportModal.tsx';

interface SplitPreviewProps {
  results: ConversionResult[];
  onBackToUpload: () => void;
}

export const SplitPreview: React.FC<SplitPreviewProps> = ({
  results,
  onBackToUpload,
}) => {
  const [activeIndex, setActiveIndex] = useState(0);
  const [syncScroll, setSyncScroll] = useState(true);
  const [isExportOpen, setIsExportOpen] = useState(false);
  const [editedMarkdowns, setEditedMarkdowns] = useState<{ [index: number]: string }>({});

  const pdfScrollRef = useRef<HTMLDivElement>(null);
  const mdScrollRef = useRef<HTMLDivElement>(null);
  const isScrollingPdf = useRef(false);
  const isScrollingMd = useRef(false);

  const currentResult = results[activeIndex] || results[0];

  if (!currentResult) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center p-8 text-center text-slate-400 bg-slate-950">
        <p className="mb-4 text-sm">Keine Konvertierungsergebnisse vorhanden.</p>
        <button
          onClick={onBackToUpload}
          className="px-4 py-2 rounded-xl bg-blue-600 hover:bg-blue-500 text-white text-xs font-medium"
        >
          Zurück zum Upload
        </button>
      </div>
    );
  }

  const activeMarkdown = editedMarkdowns[activeIndex] ?? currentResult.markdown;

  const handleMarkdownChange = (newText: string) => {
    setEditedMarkdowns((prev) => ({
      ...prev,
      [activeIndex]: newText,
    }));
  };

  const handlePdfScrollProgress = (progress: number) => {
    if (!syncScroll || isScrollingMd.current) return;
    isScrollingPdf.current = true;
    if (mdScrollRef.current) {
      const maxScroll = mdScrollRef.current.scrollHeight - mdScrollRef.current.clientHeight;
      mdScrollRef.current.scrollTop = progress * maxScroll;
    }
    setTimeout(() => {
      isScrollingPdf.current = false;
    }, 50);
  };

  const handleMdScrollProgress = (progress: number) => {
    if (!syncScroll || isScrollingPdf.current) return;
    isScrollingMd.current = true;
    if (pdfScrollRef.current) {
      const maxScroll = pdfScrollRef.current.scrollHeight - pdfScrollRef.current.clientHeight;
      pdfScrollRef.current.scrollTop = progress * maxScroll;
    }
    setTimeout(() => {
      isScrollingMd.current = false;
    }, 50);
  };

  return (
    <div className="flex-1 flex flex-col h-full overflow-hidden">
      {/* Top Application Bar */}
      <header className="h-14 bg-slate-900/90 border-b border-slate-800 px-6 flex items-center justify-between shrink-0 select-none">
        <div className="flex items-center gap-4">
          <button
            onClick={onBackToUpload}
            className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-300 border border-slate-700 text-xs transition-colors"
          >
            <ArrowLeft className="w-3.5 h-3.5" />
            <span>Neuer Import</span>
          </button>

          {/* Document Tabs */}
          <div className="flex items-center gap-1.5 overflow-x-auto max-w-md">
            {results.map((res, idx) => (
              <button
                key={idx}
                onClick={() => setActiveIndex(idx)}
                className={`flex items-center gap-1.5 px-3 py-1 rounded-lg text-xs transition-colors whitespace-nowrap ${
                  activeIndex === idx
                    ? 'bg-blue-600/20 text-blue-400 border border-blue-500/30 font-medium'
                    : 'bg-slate-800/60 hover:bg-slate-800 text-slate-400 border border-transparent'
                }`}
              >
                <FileText className="w-3 h-3 shrink-0" />
                <span className="truncate max-w-[130px]">{res.fileName}</span>
              </button>
            ))}
          </div>
        </div>

        {/* Status badges and Export trigger */}
        <div className="flex items-center gap-3">
          <div className="flex items-center gap-2 text-xs">
            <span className="flex items-center gap-1 text-emerald-400 font-mono bg-emerald-500/10 px-2.5 py-1 rounded-full border border-emerald-500/20">
              <CheckCircle className="w-3 h-3" />
              {Math.round(currentResult.fidelityRatio * 100)}% Treue
            </span>
            <span className="text-slate-400 hidden sm:inline">
              {currentResult.totalPages} {currentResult.totalPages === 1 ? 'Seite' : 'Seiten'}
            </span>
          </div>

          <button
            onClick={() => setIsExportOpen(true)}
            className="flex items-center gap-1.5 px-4 py-1.5 rounded-xl bg-blue-600 hover:bg-blue-500 text-white font-medium text-xs shadow-lg shadow-blue-600/20 transition-all active:scale-95"
          >
            <Download className="w-3.5 h-3.5" />
            <span>Exportieren</span>
          </button>
        </div>
      </header>

      {/* Main Split View Area */}
      <div className="flex-1 flex overflow-hidden">
        {/* Left pane: PDF Viewer */}
        <div className="w-1/2 h-full flex flex-col">
          <PdfViewer
            pdfBytes={currentResult.pdfBytes}
            onScrollProgress={handlePdfScrollProgress}
            scrollRef={pdfScrollRef}
          />
        </div>

        {/* Right pane: Markdown Editor */}
        <div className="w-1/2 h-full flex flex-col">
          <MarkdownEditor
            markdown={activeMarkdown}
            onChange={handleMarkdownChange}
            wordCount={currentResult.wordCount}
            syncScroll={syncScroll}
            onToggleSyncScroll={() => setSyncScroll(!syncScroll)}
            onScrollProgress={handleMdScrollProgress}
            scrollRef={mdScrollRef}
          />
        </div>
      </div>

      {/* Export Modal */}
      <ExportModal
        isOpen={isExportOpen}
        onClose={() => setIsExportOpen(false)}
        results={results.map((r, i) => ({
          ...r,
          markdown: editedMarkdowns[i] ?? r.markdown,
        }))}
        activeResultIndex={activeIndex}
      />
    </div>
  );
};
