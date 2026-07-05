import React from 'react';

export default function Header() {
  return (
    <header className="w-full px-5 py-3 border-b border-white/10 bg-[#1e1e1e] flex items-center shrink-0">
      <div className="flex items-center gap-3">
        <div className="flex items-center justify-center">
          <img src="/folders.png" alt="Filo Logo" className="w-7 h-7 object-contain" />
        </div>
        <div>
          <h1 className="text-lg font-bold tracking-tight text-white leading-none">
            Filo
          </h1>
          <p className="text-xs font-normal text-neutral-300 mt-1">
            Organize files effortlessly
          </p>
        </div>
      </div>
    </header>
  );
}
