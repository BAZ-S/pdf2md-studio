export type AppState = 'empty' | 'processing' | 'result';

export type OcrLanguage = 'deu' | 'eng' | 'deu+eng';

export interface ConversionResult {
  fileName: string;
  markdown: string;
  wordCount: number;
  totalPages: number;
  fidelityRatio: number;
  isFaithful: boolean;
  notes: string[];
  pdfBytes?: Uint8Array;
}

export interface QueueItem {
  id: string;
  fileName: string;
  filePath?: string;
  fileSize: number;
  fileBytes?: Uint8Array;
  status: 'pending' | 'processing' | 'completed' | 'error' | 'cancelled';
  progress: number;
  statusMessage: string;
  result?: ConversionResult;
  error?: string;
}

export interface OcrInfo {
  isAvailable: boolean;
  availableLanguages: string[];
  details: string;
}
