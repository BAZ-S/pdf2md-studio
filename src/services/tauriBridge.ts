import { ConversionResult, OcrInfo, OcrLanguage } from '../types.ts';

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export const isTauriEnvironment = (): boolean => {
  return typeof window !== 'undefined' && Boolean(window.__TAURI_INTERNALS__);
};

export async function fetchOcrInfo(): Promise<OcrInfo> {
  if (isTauriEnvironment()) {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const res = await invoke<{ is_available: boolean; available_languages: string[]; details: string }>('get_ocr_info');
      return {
        isAvailable: res.is_available,
        availableLanguages: res.available_languages,
        details: res.details,
      };
    } catch (e) {
      console.warn('Failed to query OCR info via Tauri invoke:', e);
    }
  }

  // Check if local desktop backend server is available
  try {
    const resp = await fetch('/api/ocr');
    if (resp.ok) {
      const data = await resp.json();
      return {
        isAvailable: data.is_available,
        availableLanguages: data.available_languages,
        details: data.details,
      };
    }
  } catch {
    // Ignore and use default
  }

  return {
    isAvailable: true,
    availableLanguages: ['deu', 'eng'],
    details: 'Lokal konfiguriert (Tesseract deu + eng)',
  };
}

function uint8ArrayToBase64(bytes: Uint8Array): string {
  let binary = '';
  const len = bytes.byteLength;
  const chunkSize = 0x8000; // 32KB
  for (let i = 0; i < len; i += chunkSize) {
    const chunk = bytes.subarray(i, Math.min(i + chunkSize, len));
    binary += String.fromCharCode.apply(null, chunk as unknown as number[]);
  }
  return btoa(binary);
}

export async function convertPdf(
  fileName: string,
  pdfBytes: Uint8Array,
  filePath?: string,
  ocrLanguage: OcrLanguage = 'deu+eng'
): Promise<ConversionResult> {
  const bytesBase64 = uint8ArrayToBase64(pdfBytes);

  if (isTauriEnvironment()) {
    const { invoke } = await import('@tauri-apps/api/core');

    if (filePath) {
      try {
        const res = await invoke<{
          file_name: string;
          markdown: string;
          word_count: number;
          total_pages: number;
          fidelity_ratio: number;
          is_faithful: boolean;
          notes: string[];
        }>('convert_pdf_path', { path: filePath, ocrLanguage });

        return {
          fileName: res.file_name,
          markdown: res.markdown,
          wordCount: res.word_count,
          totalPages: res.total_pages,
          fidelityRatio: res.fidelity_ratio,
          isFaithful: res.is_faithful,
          notes: res.notes,
          pdfBytes,
        };
      } catch (e) {
        console.warn('convert_pdf_path failed, trying bytes...', e);
      }
    }

    const res = await invoke<{
      file_name: string;
      markdown: string;
      word_count: number;
      total_pages: number;
      fidelity_ratio: number;
      is_faithful: boolean;
      notes: string[];
    }>('convert_pdf_bytes', {
      fileName,
      bytesBase64,
      ocrLanguage,
    });

    return {
      fileName: res.file_name,
      markdown: res.markdown,
      wordCount: res.word_count,
      totalPages: res.total_pages,
      fidelityRatio: res.fidelity_ratio,
      isFaithful: res.is_faithful,
      notes: res.notes,
      pdfBytes,
    };
  }

  // Call local desktop backend server
  try {
    const resp = await fetch('/api/convert', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        fileName,
        bytesBase64,
        ocrLanguage,
      }),
    });

    if (!resp.ok) {
      const errText = await resp.text();
      let errMsg = `Serverfehler (${resp.status})`;
      try {
        const errJson = JSON.parse(errText);
        if (errJson.error) errMsg = errJson.error;
      } catch {
        if (errText) errMsg = errText;
      }
      throw new Error(errMsg);
    }

    const res = await resp.json();
    return {
      fileName: res.file_name,
      markdown: res.markdown,
      wordCount: res.word_count,
      totalPages: res.total_pages,
      fidelityRatio: res.fidelity_ratio,
      isFaithful: res.is_faithful,
      notes: res.notes || [],
      pdfBytes,
    };
  } catch (e) {
    console.error('Konvertierung fehlgeschlagen:', e);
    throw new Error(e instanceof Error ? e.message : 'Verbindungsfehler zum Konvertierungsdienst');
  }
}

export async function openFileDialog(): Promise<{ name: string; path?: string; bytes: Uint8Array }[]> {
  if (isTauriEnvironment()) {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const { readFile } = await import('@tauri-apps/plugin-fs');

      const selected = await open({
        multiple: true,
        filters: [{ name: 'PDF-Dokumente', extensions: ['pdf'] }],
      });

      if (!selected) return [];

      const paths = Array.isArray(selected) ? selected : [selected];
      const results = [];

      for (const p of paths) {
        const pathStr = typeof p === 'string' ? p : (p as { path: string }).path;
        const name = pathStr.split(/[\\/]/).pop() || 'document.pdf';
        const bytes = await readFile(pathStr);
        results.push({
          name,
          path: pathStr,
          bytes,
        });
      }

      return results;
    } catch (e) {
      console.error('Tauri file dialog failed:', e);
    }
  }

  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.pdf';
    input.multiple = true;
    input.onchange = async () => {
      if (!input.files) {
        resolve([]);
        return;
      }
      const files = Array.from(input.files);
      const list = await Promise.all(
        files.map(async (file) => {
          const buffer = await file.arrayBuffer();
          return {
            name: file.name,
            bytes: new Uint8Array(buffer),
          };
        })
      );
      resolve(list);
    };
    input.click();
  });
}

export async function exportMarkdownFile(fileName: string, content: string): Promise<void> {
  if (isTauriEnvironment()) {
    try {
      const { save } = await import('@tauri-apps/plugin-dialog');
      const { writeTextFile } = await import('@tauri-apps/plugin-fs');

      const path = await save({
        defaultPath: fileName.endsWith('.md') ? fileName : `${fileName}.md`,
        filters: [{ name: 'Markdown', extensions: ['md'] }],
      });

      if (path) {
        await writeTextFile(path, content);
        return;
      }
    } catch (e) {
      console.warn('Tauri export dialog failed, using web download fallback:', e);
    }
  }

  const blob = new Blob([content], { type: 'text/markdown;charset=utf-8;' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = fileName.endsWith('.md') ? fileName : `${fileName}.md`;
  a.click();
  URL.revokeObjectURL(url);
}

export async function exportZipArchive(
  zipName: string,
  files: { name: string; content: string }[]
): Promise<void> {
  if (isTauriEnvironment()) {
    try {
      const { save } = await import('@tauri-apps/plugin-dialog');
      const { invoke } = await import('@tauri-apps/api/core');

      const path = await save({
        defaultPath: zipName.endsWith('.zip') ? zipName : `${zipName}.zip`,
        filters: [{ name: 'ZIP-Archiv', extensions: ['zip'] }],
      });

      if (path) {
        await invoke('export_zip', {
          zipPath: path,
          files,
        });
        return;
      }
    } catch (e) {
      console.warn('Tauri export zip failed:', e);
    }
  }

  for (const file of files) {
    await exportMarkdownFile(file.name, file.content);
  }
}
