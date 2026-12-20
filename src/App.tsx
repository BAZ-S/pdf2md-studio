import React, { useState, useEffect } from 'react';
import { AppState, ConversionResult, OcrInfo, OcrLanguage, QueueItem } from './types.ts';
import { DropZone } from './components/DropZone.tsx';
import { QueueView } from './components/QueueView.tsx';
import { SplitPreview } from './components/SplitPreview.tsx';
import { convertPdf, fetchOcrInfo } from './services/tauriBridge.ts';

export const App: React.FC = () => {
  const [appState, setAppState] = useState<AppState>('empty');
  const [ocrLanguage, setOcrLanguage] = useState<OcrLanguage>('deu+eng');
  const [ocrInfo, setOcrInfo] = useState<OcrInfo>({
    isAvailable: true,
    availableLanguages: ['deu', 'eng'],
    details: 'Wird geladen...',
  });
  const [queue, setQueue] = useState<QueueItem[]>([]);
  const [results, setResults] = useState<ConversionResult[]>([]);

  useEffect(() => {
    fetchOcrInfo().then(setOcrInfo).catch(console.error);
  }, []);

  const handleFilesSelected = (files: { name: string; bytes: Uint8Array; path?: string }[]) => {
    if (files.length === 0) return;

    const newItems: QueueItem[] = files.map((f, idx) => ({
      id: `${Date.now()}-${idx}-${f.name}`,
      fileName: f.name,
      filePath: f.path,
      fileSize: f.bytes.length,
      fileBytes: f.bytes,
      status: 'pending',
      progress: 0,
      statusMessage: 'Wartend...',
    }));

    setQueue(newItems);
    setAppState('processing');
    processQueue(newItems, ocrLanguage);
  };

  const processQueue = async (items: QueueItem[], lang: OcrLanguage) => {
    const updatedQueue = [...items];
    const collectedResults: ConversionResult[] = [];

    for (let i = 0; i < updatedQueue.length; i++) {
      const item = updatedQueue[i];
      if (item.status === 'cancelled') continue;

      // Update status to processing
      updatedQueue[i] = {
        ...item,
        status: 'processing',
        progress: 25,
        statusMessage: 'Text & Metadaten werden extrahiert...',
      };
      setQueue([...updatedQueue]);

      try {
        // Step 2 progress
        setTimeout(() => {
          setQueue((prev) => {
            const copy = [...prev];
            if (copy[i] && copy[i].status === 'processing') {
              copy[i] = {
                ...copy[i],
                progress: 65,
                statusMessage: 'Struktur & Tabellen werden rekonstruiert...',
              };
            }
            return copy;
          });
        }, 300);

        if (!item.fileBytes) {
          throw new Error('Dateiinhalt konnte nicht gelesen werden');
        }

        const res = await convertPdf(item.fileName, item.fileBytes, item.filePath, lang);

        updatedQueue[i] = {
          ...item,
          status: 'completed',
          progress: 100,
          statusMessage: 'Erfolgreich konvertiert',
          result: res,
        };
        collectedResults.push(res);
        setQueue([...updatedQueue]);
      } catch (err) {
        const errorMsg = err instanceof Error ? err.message : String(err);
        updatedQueue[i] = {
          ...item,
          status: 'error',
          progress: 100,
          statusMessage: 'Fehler bei der Konvertierung',
          error: errorMsg,
        };
        setQueue([...updatedQueue]);
      }
    }

    setResults(collectedResults);
    if (collectedResults.length > 0 && updatedQueue.every((item) => ['completed', 'error', 'cancelled'].includes(item.status))) {
      setTimeout(() => {
        setAppState('result');
      }, 600);
    }
  };

  const handleCancelItem = (id: string) => {
    setQueue((prev) =>
      prev.map((item) => (item.id === id ? { ...item, status: 'cancelled', statusMessage: 'Abgebrochen' } : item))
    );
  };

  const handleCancelAll = () => {
    setQueue((prev) =>
      prev.map((item) =>
        item.status === 'pending' || item.status === 'processing'
          ? { ...item, status: 'cancelled', statusMessage: 'Abgebrochen' }
          : item
      )
    );
    setAppState('empty');
  };

  // Dev-only helper: loads public/test.pdf if present (not shipped in release builds).
  const handleLoadTestPdf = async () => {
    try {
      const resp = await fetch('/test.pdf');
      if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
      const pdfBytes = new Uint8Array(await resp.arrayBuffer());
      handleFilesSelected([{ name: 'test.pdf', bytes: pdfBytes }]);
    } catch (e) {
      console.error('Failed to load test.pdf:', e);
      alert('Konnte test.pdf nicht automatisch laden: ' + String(e));
    }
  };

  return (
    <main className="h-screen w-screen flex flex-col bg-slate-950 overflow-hidden text-slate-100">
      {appState === 'empty' && (
        <DropZone
          onFilesSelected={handleFilesSelected}
          ocrLanguage={ocrLanguage}
          onOcrLanguageChange={setOcrLanguage}
          ocrInfo={ocrInfo}
          onLoadTestPdf={import.meta.env.DEV ? handleLoadTestPdf : undefined}
        />
      )}

      {appState === 'processing' && (
        <QueueView
          queue={queue}
          onCancelItem={handleCancelItem}
          onCancelAll={handleCancelAll}
          onProceedToResults={() => setAppState('result')}
        />
      )}

      {appState === 'result' && (
        <SplitPreview
          results={results}
          onBackToUpload={() => setAppState('empty')}
        />
      )}
    </main>
  );
};
