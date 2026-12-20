import React, { useMemo, useEffect } from 'react';
import { ExternalLink, Download, FileText } from 'lucide-react';

interface PdfViewerProps {
  pdfBytes?: Uint8Array;
  onScrollProgress?: (progress: number) => void;
  scrollRef?: React.RefObject<HTMLDivElement>;
}

export const PdfViewer: React.FC<PdfViewerProps> = ({
  pdfBytes,
}) => {
  const blobUrl = useMemo(() => {
    if (!pdfBytes || pdfBytes.length === 0) return null;
    const blob = new Blob([pdfBytes as unknown as BlobPart], { type: 'application/pdf' });
    return URL.createObjectURL(blob);
  }, [pdfBytes]);

  useEffect(() => {
    return () => {
      if (blobUrl) {
        URL.revokeObjectURL(blobUrl);
      }
    };
  }, [blobUrl]);

  const handleOpenInTab = () => {
    if (blobUrl) {
      window.open(blobUrl, '_blank');
    }
  };

  const handleDownload = () => {
    if (!blobUrl) return;
    const a = document.createElement('a');
    a.href = blobUrl;
    a.download = 'original_document.pdf';
    a.click();
  };

  return (
    <div className="flex-1 flex flex-col h-full bg-slate-950 border-r border-slate-800 overflow-hidden select-none">
      {/* Top Header Bar */}
      <div className="flex items-center justify-between px-4 py-2.5 bg-slate-900 border-b border-slate-800 text-xs text-slate-300">
        <div className="flex items-center gap-2">
          <FileText className="w-3.5 h-3.5 text-blue-400" />
          <span className="font-semibold text-slate-200">PDF-Originalansicht</span>
          <span className="text-slate-500">|</span>
          <span className="text-slate-400">Vollständiges Dokument</span>
        </div>

        <div className="flex items-center gap-2">
          <button
            onClick={handleDownload}
            disabled={!blobUrl}
            className="flex items-center gap-1 px-2.5 py-1 rounded-lg bg-slate-800 hover:bg-slate-700 disabled:opacity-40 border border-slate-700 text-slate-200 transition-colors"
            title="PDF herunterladen"
          >
            <Download className="w-3.5 h-3.5" />
            <span className="hidden sm:inline">Download</span>
          </button>
          <button
            onClick={handleOpenInTab}
            disabled={!blobUrl}
            className="flex items-center gap-1 px-2.5 py-1 rounded-lg bg-slate-800 hover:bg-slate-700 disabled:opacity-40 border border-slate-700 text-slate-200 transition-colors"
            title="In neuem Browser-Tab öffnen"
          >
            <ExternalLink className="w-3.5 h-3.5" />
            <span className="hidden sm:inline">Neuer Tab</span>
          </button>
        </div>
      </div>

      {/* PDF Viewer Container */}
      <div className="flex-1 w-full h-full bg-slate-950 relative overflow-hidden">
        {blobUrl ? (
          <object
            data={`${blobUrl}#toolbar=1&view=FitH`}
            type="application/pdf"
            className="w-full h-full block border-0 bg-slate-900"
          >
            <iframe
              src={`${blobUrl}#toolbar=1`}
              className="w-full h-full border-0 bg-slate-900"
              title="PDF Dokument"
            >
              <div className="flex flex-col items-center justify-center h-full text-slate-400 gap-3 p-6">
                <p>Der Browser unterstützt keine direkte PDF-Einbettung.</p>
                <button
                  onClick={handleOpenInTab}
                  className="px-4 py-2 rounded-lg bg-blue-600 text-white text-xs font-medium"
                >
                  In externem Viewer öffnen
                </button>
              </div>
            </iframe>
          </object>
        ) : (
          <div className="flex flex-col items-center justify-center h-full text-slate-500 text-xs">
            <FileText className="w-8 h-8 mb-2 opacity-40" />
            <span>Keine PDF-Daten verfügbar</span>
          </div>
        )}
      </div>
    </div>
  );
};
