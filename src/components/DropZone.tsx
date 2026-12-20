import React, { useState, useRef } from 'react';
import { UploadCloud, FileText, Languages, Sparkles } from 'lucide-react';
import { OcrLanguage, OcrInfo } from '../types.ts';
import { openFileDialog } from '../services/tauriBridge.ts';

interface DropZoneProps {
  onFilesSelected: (files: { name: string; bytes: Uint8Array; path?: string }[]) => void;
  ocrLanguage: OcrLanguage;
  onOcrLanguageChange: (lang: OcrLanguage) => void;
  ocrInfo: OcrInfo;
  onLoadTestPdf?: () => void;
}

export const DropZone: React.FC<DropZoneProps> = ({
  onFilesSelected,
  ocrLanguage,
  onOcrLanguageChange,
  ocrInfo,
  onLoadTestPdf,
}) => {
  const [isDragOver, setIsDragOver] = useState(false);
  const dropRef = useRef<HTMLDivElement>(null);

  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setIsDragOver(true);
  };

  const handleDragLeave = (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setIsDragOver(false);
  };

  const handleDrop = async (e: React.DragEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setIsDragOver(false);

    if (e.dataTransfer.files && e.dataTransfer.files.length > 0) {
      const files = Array.from(e.dataTransfer.files).filter((f) =>
        f.name.toLowerCase().endsWith('.pdf')
      );
      if (files.length === 0) return;

      const items = await Promise.all(
        files.map(async (f) => {
          const buf = await f.arrayBuffer();
          return {
            name: f.name,
            bytes: new Uint8Array(buf),
          };
        })
      );
      onFilesSelected(items);
    }
  };

  const handleBrowseClick = async () => {
    const selected = await openFileDialog();
    if (selected.length > 0) {
      onFilesSelected(selected);
    }
  };

  return (
    <div className="flex-1 flex flex-col items-center justify-center p-8 max-w-4xl mx-auto w-full">
      {/* Top Header */}
      <div className="text-center mb-8">
        <div className="inline-flex items-center justify-center w-16 h-16 rounded-2xl bg-blue-600/10 border border-blue-500/20 text-blue-400 mb-4 shadow-lg shadow-blue-500/5">
          <FileText className="w-8 h-8" />
        </div>
        <h1 className="text-3xl font-bold tracking-tight text-white mb-2">
          PDF zu Markdown Konverter
        </h1>
        <p className="text-slate-400 max-w-lg mx-auto text-sm">
          Lokale, hochpräzise Konvertierung mit automatischer Tabellenerkennung, 
          Mehrspalten-Layouts, Überschriften-Clustering und Tesseract OCR-Fallback.
        </p>
      </div>

      {/* Main Drag & Drop Card */}
      <div
        ref={dropRef}
        onDragOver={handleDragOver}
        onDragLeave={handleDragLeave}
        onDrop={handleDrop}
        onClick={handleBrowseClick}
        className={`w-full border-2 border-dashed rounded-2xl p-12 text-center cursor-pointer transition-all duration-200 flex flex-col items-center justify-center group ${
          isDragOver
            ? 'border-blue-500 bg-blue-500/10 scale-[1.01]'
            : 'border-slate-800 hover:border-slate-700 bg-slate-900/50 hover:bg-slate-900/80 shadow-2xl'
        }`}
      >
        <div className="w-16 h-16 rounded-full bg-slate-800/80 group-hover:bg-blue-600/20 flex items-center justify-center text-slate-400 group-hover:text-blue-400 mb-4 transition-colors">
          <UploadCloud className="w-8 h-8" />
        </div>
        <p className="text-lg font-medium text-slate-200 mb-1">
          PDF-Dateien hier hineinziehen
        </p>
        <p className="text-xs text-slate-500 mb-6">
          oder klicken, um Dokumente von der Festplatte auszuwählen (Batch-fähig)
        </p>

        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            handleBrowseClick();
          }}
          className="px-5 py-2.5 rounded-xl bg-blue-600 hover:bg-blue-500 text-white font-medium text-sm transition-all shadow-lg shadow-blue-600/25 active:scale-95"
        >
          Dateien auswählen
        </button>
      </div>

      {/* Bottom Settings Toolbar */}
      <div className="mt-8 w-full flex flex-wrap items-center justify-between gap-4 p-4 rounded-xl bg-slate-900/60 border border-slate-800 text-xs text-slate-400">
        <div className="flex items-center gap-3">
          <div className="flex items-center gap-1.5 text-slate-300 font-medium">
            <Languages className="w-4 h-4 text-blue-400" />
            <span>OCR-Sprache:</span>
          </div>
          <select
            value={ocrLanguage}
            onChange={(e) => onOcrLanguageChange(e.target.value as OcrLanguage)}
            className="bg-slate-800 border border-slate-700 rounded-lg px-2.5 py-1 text-slate-200 focus:outline-none focus:border-blue-500"
          >
            <option value="deu">Deutsch (deu)</option>
            <option value="eng">Englisch (eng)</option>
            <option value="deu+eng">Deutsch + Englisch (deu+eng)</option>
          </select>
          <span className="text-slate-500">|</span>
          <span className="flex items-center gap-1.5 text-emerald-400">
            <span className="w-2 h-2 rounded-full bg-emerald-400 animate-pulse" />
            {ocrInfo.isAvailable ? 'OCR aktiv' : 'OCR nicht installiert'}
          </span>
        </div>

        {onLoadTestPdf && (
          <div className="flex items-center gap-3">
            <button
              type="button"
              onClick={onLoadTestPdf}
              className="flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-200 border border-slate-700 transition-colors"
            >
              <Sparkles className="w-3.5 h-3.5 text-amber-400" />
              <span>Test-PDF laden</span>
            </button>
          </div>
        )}
      </div>
    </div>
  );
};
