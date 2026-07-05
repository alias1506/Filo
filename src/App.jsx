import React, { useState, useEffect } from 'react';
import Header from './components/Header.jsx';
import DriveSelector from './components/DriveSelector.jsx';
import AnalyzeSection from './components/AnalyzeSection.jsx';
import CategoryList from './components/CategoryList.jsx';
import OrganizeFooter from './components/OrganizeFooter.jsx';

import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import { listen as tauriListen } from '@tauri-apps/api/event';

// Safely invoke Tauri commands or fallback for web preview
async function invoke(cmd, args) {
  if (typeof window !== 'undefined' && !window.__TAURI_INTERNALS__) {
    console.warn('Tauri API not found, running in web preview mode.');
    if (cmd === 'get_drives') return ['C:\\', 'D:\\', 'E:\\'];
    if (cmd === 'start_scan') return { total_files: 54, counts: { Images: 30, Videos: 10, Documents: 14 } };
    if (cmd === 'start_organize') return { moved_count: 54, skipped_count: 0 };
    return null;
  }
  return tauriInvoke(cmd, args);
}

// Safely listen to Tauri events or fallback for web preview
async function listen(event, cb) {
  if (typeof window !== 'undefined' && !window.__TAURI_INTERNALS__) {
    return () => {};
  }
  return tauriListen(event, cb);
}

export default function App() {
  const [drives, setDrives] = useState([]);
  const [selectedDrive, setSelectedDrive] = useState('');
  const [status, setStatus] = useState('ready'); // 'ready' | 'scanning' | 'organizing' | 'completed' | 'nothing' | 'error'
  const [progressText, setProgressText] = useState('');
  const [scanResults, setScanResults] = useState(null);
  const [organizeSummary, setOrganizeSummary] = useState(null);
  const [isRefreshing, setIsRefreshing] = useState(false);
  const [isDarkMode, setIsDarkMode] = useState(true);

  // Apply dark mode class to root HTML
  useEffect(() => {
    if (isDarkMode) {
      document.documentElement.classList.add('dark');
    } else {
      document.documentElement.classList.remove('dark');
    }
  }, [isDarkMode]);

  // Load available drives on startup
  const fetchDrives = async () => {
    setIsRefreshing(true);
    try {
      const res = await invoke('get_drives');
      if (Array.isArray(res)) {
        setDrives(res);
        const hasSelected = res.some((d) => (typeof d === 'string' ? d === selectedDrive : d.id === selectedDrive));
        if (!selectedDrive || !hasSelected) {
          // Default to first non-C drive, or first available
          const nonC = res.find((d) => {
            const idStr = typeof d === 'string' ? d : d.id;
            return !idStr.toUpperCase().startsWith('C');
          });
          const chosen = nonC || res[0];
          setSelectedDrive(chosen ? (typeof chosen === 'string' ? chosen : chosen.id) : '');
        }
      }
    } catch (err) {
      console.error('Failed to fetch drives:', err);
      setStatus('error');
      setProgressText(String(err));
    } finally {
      setIsRefreshing(false);
    }
  };

  useEffect(() => {
    fetchDrives();
  }, []);

  // Set up Tauri event listeners for background progress
  useEffect(() => {
    let unlistenScan = () => {};
    let unlistenOrg = () => {};

    async function setupListeners() {
      try {
        unlistenScan = await listen('scan-progress', (event) => {
          setProgressText(`Scanning... (${event.payload.scanned_count} files found)`);
        });

        unlistenOrg = await listen('organize-progress', (event) => {
          const { moved, skipped, total, current_file } = event.payload;
          setProgressText(`Organizing... (${moved + skipped}/${total}): ${current_file}`);
        });
      } catch (e) {
        console.warn('Failed to attach event listeners:', e);
      }
    }

    setupListeners();
    return () => {
      unlistenScan();
      unlistenOrg();
    };
  }, []);

  const handleAnalyze = async () => {
    if (!selectedDrive) return;
    setStatus('scanning');
    setProgressText('Scanning root directory...');
    setScanResults(null);
    setOrganizeSummary(null);

    try {
      const results = await invoke('start_scan', { drivePath: selectedDrive });
      setScanResults(results);
      if (results && results.total_files === 0) {
        setStatus('nothing');
        setProgressText('');
      } else {
        setStatus('ready');
        setProgressText('Analysis complete. Ready to organize files.');
      }
    } catch (err) {
      console.error('Scan failed:', err);
      setStatus('error');
      setProgressText(String(err));
    }
  };

  const handleOrganize = async () => {
    if (!selectedDrive || !scanResults || scanResults.total_files === 0) return;
    setStatus('organizing');
    setProgressText('Organizing files...');
    setOrganizeSummary(null);

    try {
      const summary = await invoke('start_organize', {
        drivePath: selectedDrive,
        files: scanResults.files,
      });
      setOrganizeSummary(summary);
      setStatus('completed');
      setProgressText('');
      
      // Automatically re-scan to refresh UI counts
      const freshResults = await invoke('start_scan', { drivePath: selectedDrive });
      setScanResults(freshResults);
    } catch (err) {
      console.error('Organize failed:', err);
      setStatus('error');
      setProgressText(String(err));
    }
  };

  const isBusy = status === 'scanning' || status === 'organizing';

  return (
    <div className="w-full h-screen max-h-screen overflow-hidden flex flex-col justify-between bg-[#1e1e1e] text-white select-none font-sans">
      <Header />

      <div className="flex-1 w-full overflow-hidden pt-4 pb-0 flex flex-col justify-between min-h-0">
        <div className="px-5 flex-1 flex flex-col gap-3 min-h-0">
          <DriveSelector
            drives={drives}
            selectedDrive={selectedDrive}
            onSelectDrive={setSelectedDrive}
            onRefresh={fetchDrives}
            isBusy={isBusy}
            isRefreshing={isRefreshing}
            targetDir={scanResults?.target_dir}
          />

          <AnalyzeSection
            onAnalyze={handleAnalyze}
            canAnalyze={!!selectedDrive}
            isScanning={status === 'scanning'}
          />

          <CategoryList
            scanResults={scanResults}
            isScanning={status === 'scanning'}
            isOrganizing={status === 'organizing'}
            progressText={progressText}
          />
        </div>

        <OrganizeFooter
          onOrganize={handleOrganize}
          canOrganize={!!selectedDrive && scanResults && scanResults.total_files > 0}
          isOrganizing={status === 'organizing'}
          status={status}
          progressText={progressText}
          organizeSummary={organizeSummary}
        />
      </div>
    </div>
  );
}
