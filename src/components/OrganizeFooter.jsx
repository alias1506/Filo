import React from 'react';
import { Loader2 } from 'lucide-react';

export default function OrganizeFooter({
  onOrganize,
  canOrganize,
  isOrganizing,
  status,
  progressText,
  organizeSummary,
}) {
  return (
    <div className="w-full shrink-0">
      <div className="px-5 py-3">
        <button
          onClick={onOrganize}
          disabled={!canOrganize || isOrganizing}
          className="w-full py-2 px-3.5 rounded-lg bg-white hover:bg-neutral-100 active:bg-neutral-200 text-black font-semibold text-xs transition-all flex items-center justify-center gap-2 focus:outline-none disabled:opacity-40 disabled:cursor-not-allowed shadow-xs"
        >
          {isOrganizing ? (
            <>
              <Loader2 className="w-4 h-4 animate-spin text-black" />
              <span>Organizing...</span>
            </>
          ) : (
            <span>Organize Files</span>
          )}
        </button>
      </div>

      <div className="w-full border-t border-white/10 px-5 py-2.5 bg-transparent text-xs font-normal text-neutral-300 flex items-center justify-between">
        <span className="truncate">
          {status === 'ready' && (progressText || 'Ready to organize files')}
          {status === 'scanning' && (progressText || 'Scanning...')}
          {status === 'organizing' && (progressText || 'Organizing files...')}
          {status === 'nothing' && 'Nothing to organize'}
          {status === 'completed' && organizeSummary && (
            <span className="text-white font-medium">
              {organizeSummary.moved_count} moved
              {organizeSummary.skipped_count > 0 ? (
                <span className="text-amber-400 ml-1">
                  | {organizeSummary.skipped_count} skipped (in use by another app)
                </span>
              ) : (
                ' | Completed successfully'
              )}
            </span>
          )}
          {status === 'error' && (
            <span className="text-red-400 font-medium">
              Error: {progressText}
            </span>
          )}
        </span>
      </div>
    </div>
  );
}
