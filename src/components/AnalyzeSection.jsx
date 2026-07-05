import React from 'react';
import { Loader2 } from 'lucide-react';

export default function AnalyzeSection({ onAnalyze, canAnalyze, isScanning }) {
  return (
    <div className="w-full">
      <button
        onClick={onAnalyze}
        disabled={!canAnalyze || isScanning}
        className="w-full py-2 px-3.5 rounded-lg bg-white hover:bg-neutral-100 active:bg-neutral-200 text-black font-semibold text-xs transition-all flex items-center justify-center gap-2 focus:outline-none disabled:opacity-40 disabled:cursor-not-allowed shadow-xs"
      >
        {isScanning ? (
          <>
            <Loader2 className="w-4 h-4 animate-spin text-black" />
            <span>Analyzing...</span>
          </>
        ) : (
          <span>Analyze</span>
        )}
      </button>
    </div>
  );
}
