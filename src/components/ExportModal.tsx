import React, { useState } from 'react';
import { X, Download, Archive, FileText } from 'lucide-react';
import { ConversionResult } from '../types.ts';
import { exportMarkdownFile, exportZipArchive } from '../services/tauriBridge.ts';

interface ExportModalProps {
  isOpen: boolean;
  onClose: () => void;
  results: ConversionResult[];
  activeResultIndex: number;
}

export const ExportModal: React.FC<ExportModalProps> = ({
  isOpen,
  onClose,
  results,
  activeResultIndex,
}) => {
  const [imageMode, setImageMode] = useState<'inline' | 'assets'>('inline');
  const [exportType, setExportType] = useState<'single' | 'zip'>('single');

  if (!isOpen || results.length === 0) return null;

  const currentResult = results[activeResultIndex] || results[0];

  const handleExport = async () => {
    if (exportType === 'single') {
      const fileName = currentResult.fileName.replace(/\.pdf$/i, '.md');
      await exportMarkdownFile(fileName, currentResult.markdown);
    } else {
      const zipName = `export_batch_${Date.now()}.zip`;
      const files = results.map((r) => ({
        name: r.fileName.replace(/\.pdf$/i, '.md'),
        content: r.markdown,
      }));
      await exportZipArchive(zipName, files);
    }
    onClose();
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/70 backdrop-blur-sm animate-fade-in">
      <div className="w-full max-w-md bg-slate-900 border border-slate-800 rounded-2xl shadow-2xl overflow-hidden">
        {/* Modal Header */}
        <div className="flex items-center justify-between px-6 py-4 border-b border-slate-800">
          <div className="flex items-center gap-2 text-white font-semibold text-sm">
            <Download className="w-4 h-4 text-blue-400" />
            <span>Markdown exportieren</span>
          </div>
          <button
            onClick={onClose}
            className="text-slate-400 hover:text-white p-1 transition-colors"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Modal Body */}
        <div className="p-6 space-y-6 text-xs text-slate-300">
          {/* Format selection */}
          <div className="space-y-2">
            <label className="font-semibold text-slate-200">Export-Format</label>
            <div className="grid grid-cols-2 gap-3">
              <button
                type="button"
                onClick={() => setExportType('single')}
                className={`flex flex-col items-center justify-center p-3 rounded-xl border text-center transition-all ${
                  exportType === 'single'
                    ? 'border-blue-500 bg-blue-600/10 text-white shadow-lg shadow-blue-500/10'
                    : 'border-slate-800 bg-slate-800/40 text-slate-400 hover:border-slate-700'
                }`}
              >
                <FileText className="w-5 h-5 mb-1.5 text-blue-400" />
                <span className="font-medium">Einzelne .md</span>
                <span className="text-[10px] text-slate-500 mt-0.5">Aktives Dokument</span>
              </button>

              <button
                type="button"
                onClick={() => setExportType('zip')}
                className={`flex flex-col items-center justify-center p-3 rounded-xl border text-center transition-all ${
                  exportType === 'zip'
                    ? 'border-blue-500 bg-blue-600/10 text-white shadow-lg shadow-blue-500/10'
                    : 'border-slate-800 bg-slate-800/40 text-slate-400 hover:border-slate-700'
                }`}
              >
                <Archive className="w-5 h-5 mb-1.5 text-blue-400" />
                <span className="font-medium">Batch ZIP-Archiv</span>
                <span className="text-[10px] text-slate-500 mt-0.5">{results.length} Dokumente</span>
              </button>
            </div>
          </div>

          {/* Image handling option */}
          <div className="space-y-2">
            <label className="font-semibold text-slate-200">Eingebettete Bilder</label>
            <div className="space-y-2">
              <label className="flex items-center gap-3 p-3 rounded-xl bg-slate-800/40 border border-slate-800 cursor-pointer hover:bg-slate-800/60 transition-colors">
                <input
                  type="radio"
                  name="imageMode"
                  checked={imageMode === 'inline'}
                  onChange={() => setImageMode('inline')}
                  className="text-blue-600 focus:ring-0"
                />
                <div>
                  <div className="font-medium text-slate-200">Inline Base64</div>
                  <div className="text-[11px] text-slate-400">Selbsttragende Markdown-Datei, keine externen Dateien</div>
                </div>
              </label>

              <label className="flex items-center gap-3 p-3 rounded-xl bg-slate-800/40 border border-slate-800 cursor-pointer hover:bg-slate-800/60 transition-colors">
                <input
                  type="radio"
                  name="imageMode"
                  checked={imageMode === 'assets'}
                  onChange={() => setImageMode('assets')}
                  className="text-blue-600 focus:ring-0"
                />
                <div>
                  <div className="font-medium text-slate-200">Separater assets/ Ordner</div>
                  <div className="text-[11px] text-slate-400">Bilder als separate PNG-Dateien mit relativen Verlinkungen</div>
                </div>
              </label>
            </div>
          </div>
        </div>

        {/* Modal Footer */}
        <div className="flex items-center justify-end gap-3 px-6 py-4 bg-slate-950 border-t border-slate-800">
          <button
            type="button"
            onClick={onClose}
            className="px-4 py-2 rounded-xl text-xs font-medium text-slate-400 hover:text-slate-200 transition-colors"
          >
            Abbrechen
          </button>
          <button
            type="button"
            onClick={handleExport}
            className="flex items-center gap-1.5 px-5 py-2 rounded-xl text-xs font-medium bg-blue-600 hover:bg-blue-500 text-white transition-all shadow-lg shadow-blue-600/20 active:scale-95"
          >
            <Download className="w-3.5 h-3.5" />
            <span>Jetzt exportieren</span>
          </button>
        </div>
      </div>
    </div>
  );
};
