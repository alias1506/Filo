import React from 'react';
import { Image, Video, FileText, Music, Archive, Code, Package, FolderOpen, Loader2, AppWindow } from 'lucide-react';

const CATEGORY_META = {
  Images: { icon: Image, label: 'Images', color: 'text-slate-800 bg-slate-100 dark:text-slate-200 dark:bg-slate-800' },
  Videos: { icon: Video, label: 'Videos', color: 'text-slate-800 bg-slate-100 dark:text-slate-200 dark:bg-slate-800' },
  Documents: { icon: FileText, label: 'Documents', color: 'text-slate-800 bg-slate-100 dark:text-slate-200 dark:bg-slate-800' },
  Music: { icon: Music, label: 'Music', color: 'text-slate-800 bg-slate-100 dark:text-slate-200 dark:bg-slate-800' },
  Archives: { icon: Archive, label: 'Archives', color: 'text-slate-800 bg-slate-100 dark:text-slate-200 dark:bg-slate-800' },
  Code: { icon: Code, label: 'Code', color: 'text-slate-800 bg-slate-100 dark:text-slate-200 dark:bg-slate-800' },
  Apps: { icon: AppWindow, label: 'Apps', color: 'text-slate-800 bg-slate-100 dark:text-slate-200 dark:bg-slate-800' },
  Others: { icon: Package, label: 'Others', color: 'text-slate-800 bg-slate-100 dark:text-slate-200 dark:bg-slate-800' },
};

export default function CategoryList({ scanResults, isScanning, isOrganizing, progressText }) {
  if (isScanning || isOrganizing) {
    return (
      <div className="w-full flex-1 min-h-0 p-5 rounded-lg border border-white/10 bg-transparent flex flex-col items-center justify-center text-center animate-fade-in">
        <Loader2 className="w-7 h-7 animate-spin text-white mb-2 stroke-[1.8]" />
        <span className="text-xs font-medium text-white">
          {isScanning ? 'Analyzing Drive...' : 'Organizing Files...'}
        </span>
        <span className="text-[11px] text-neutral-400 mt-1 max-w-xs truncate">
          {progressText || (isScanning ? 'Scanning root directory for loose files...' : 'Moving files into category folders...')}
        </span>
      </div>
    );
  }

  const hasResults = scanResults && scanResults.total_files > 0;

  if (!hasResults) {
    return (
      <div className="w-full flex-1 min-h-0 p-5 rounded-lg border border-white/10 bg-transparent flex flex-col items-center justify-center text-center">
        <FolderOpen className="w-7 h-7 stroke-[1.5] text-neutral-500 mb-2" />
        <span className="text-xs font-medium text-neutral-300">
          {!scanResults ? 'Ready to analyze drive' : 'No files found to organize'}
        </span>
        <span className="text-[11px] text-neutral-500 mt-1 max-w-xs">
          {!scanResults
            ? 'Select a drive and click Analyze to view categorised files.'
            : 'Loose files in the drive root or Downloads folder will appear here.'}
        </span>
      </div>
    );
  }

  const activeCategories = Object.entries(scanResults.counts || {})
    .filter(([_, count]) => count > 0)
    .sort(([catA], [catB]) => {
      const order = ['Images', 'Videos', 'Documents', 'Music', 'Archives', 'Code', 'Apps', 'Others'];
      return order.indexOf(catA) - order.indexOf(catB);
    });

  return (
    <div className="w-full flex-1 min-h-0 flex flex-col">
      <div className="w-full flex-1 min-h-0 p-3 rounded-lg border border-white/10 bg-transparent overflow-y-auto space-y-2.5">
        {activeCategories.map(([category, count]) => {
          const meta = CATEGORY_META[category] || CATEGORY_META.Others;
          const Icon = meta.icon;

          return (
            <div
              key={category}
              className="flex items-center justify-between px-1 text-xs text-neutral-200"
            >
              <div className="flex items-center">
                <Icon className="w-3.5 h-3.5 text-neutral-300 stroke-[1.8] shrink-0" />
                <span className="ml-2.5 font-normal text-white">
                  {meta.label}
                </span>
              </div>

              <div className="flex-1 mx-3 border-b-2 border-dotted border-neutral-600/70 h-3"></div>

              <span className="font-mono text-xs font-medium text-white">
                {count}
              </span>
            </div>
          );
        })}
      </div>
    </div>
  );
}
