import React, { useState, useRef, useEffect } from 'react';
import { RefreshCw, ChevronDown, Check } from 'lucide-react';

export default function DriveSelector({
  drives,
  selectedDrive,
  onSelectDrive,
  onRefresh,
  isBusy,
  isRefreshing,
  targetDir,
}) {
  const [isOpen, setIsOpen] = useState(false);
  const dropdownRef = useRef(null);

  useEffect(() => {
    function handleClickOutside(event) {
      if (dropdownRef.current && !dropdownRef.current.contains(event.target)) {
        setIsOpen(false);
      }
    }
    document.addEventListener('mousedown', handleClickOutside);
    return () => document.removeEventListener('mousedown', handleClickOutside);
  }, []);

  const currentDriveObj = drives.find((d) => (typeof d === 'string' ? d === selectedDrive : d.id === selectedDrive));
  const currentDisplay = currentDriveObj
    ? (typeof currentDriveObj === 'string' ? `Drive: [${currentDriveObj}]` : currentDriveObj.display)
    : `Drive: [${selectedDrive || 'No Drive Selected'}]`;

  return (
    <div className="w-full flex flex-col gap-1">
      <div className="w-full flex items-center gap-2">
        <div className="flex-1 relative" ref={dropdownRef}>
          <div
            onClick={() => !isBusy && setIsOpen(!isOpen)}
            className={`w-full pl-3.5 pr-3 py-2 text-xs font-normal rounded-lg bg-[#2a2a2a] text-white border border-white/10 hover:border-white/20 transition-all flex items-center justify-between select-none ${
              isBusy ? 'opacity-50 cursor-not-allowed' : 'cursor-pointer'
            }`}
          >
            <span className="truncate pr-2">{currentDisplay}</span>
            <ChevronDown
              className={`w-3.5 h-3.5 text-neutral-300 transition-transform duration-200 shrink-0 ${
                isOpen ? 'rotate-180' : ''
              }`}
            />
          </div>

          {isOpen && !isBusy && (
            <div className="absolute left-0 right-0 top-full mt-1 z-50 bg-[#28282b] border border-white/10 rounded-lg shadow-xl overflow-hidden py-1 max-h-48 overflow-y-auto animate-fade-in">
              {drives.length === 0 ? (
                <div className="px-3 py-2 text-xs text-neutral-500 text-center">
                  No drives found
                </div>
              ) : (
                drives.map((drive) => {
                  const driveId = typeof drive === 'string' ? drive : drive.id;
                  const driveDisplay = typeof drive === 'string' ? `Drive: [${drive}]` : drive.display;
                  const isSelected = selectedDrive === driveId;

                  return (
                    <div
                      key={driveId}
                      onClick={() => {
                        onSelectDrive(driveId);
                        setIsOpen(false);
                      }}
                      className={`px-3 py-2 text-xs font-medium cursor-pointer transition-colors flex items-center justify-between ${
                        isSelected
                          ? 'bg-white/10 text-white font-semibold'
                          : 'text-neutral-300 hover:bg-white/5 hover:text-white'
                      }`}
                    >
                      <span className="truncate pr-2">{driveDisplay}</span>
                      {isSelected && (
                        <Check className="w-3.5 h-3.5 text-white shrink-0" />
                      )}
                    </div>
                  );
                })
              )}
            </div>
          )}
        </div>

        <button
          onClick={onRefresh}
          disabled={isBusy || isRefreshing}
          title="Refresh available drives"
          className="p-2 rounded-lg bg-[#2a2a2a] text-white border border-white/10 hover:bg-[#323235] hover:border-white/20 disabled:opacity-50 disabled:cursor-not-allowed transition-all shrink-0 flex items-center justify-center focus:outline-none"
        >
          <RefreshCw
            className={`w-4 h-4 stroke-[1.8] ${
              isRefreshing ? 'animate-spin text-white' : ''
            }`}
          />
        </button>
      </div>
    </div>
  );
}
