<div align="center">
  <img src="public/folders.png" alt="Filo Logo" width="80" height="80" />
  <h1>Filo</h1>
  <p><strong>Organize files effortlessly across your drives in seconds.</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Tauri-2.0-24C8DB?style=for-the-badge&logo=tauri&logoColor=white" alt="Tauri" />
    <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
    <img src="https://img.shields.io/badge/React-20232A?style=for-the-badge&logo=react&logoColor=61DAFB" alt="React" />
    <img src="https://img.shields.io/badge/Vite-646CFF?style=for-the-badge&logo=vite&logoColor=white" alt="Vite" />
    <img src="https://img.shields.io/badge/Tailwind_CSS-38B2AC?style=for-the-badge&logo=tailwind-css&logoColor=white" alt="Tailwind CSS" />
    <img src="https://img.shields.io/badge/License-MIT-blue.svg?style=for-the-badge" alt="License" />
  </p>
</div>

---

## 🌟 About Filo

**Filo** is a modern, blazing-fast desktop application engineered to bring order to chaotic storage drives. Built with the lightweight power of **Tauri v2**, **Rust**, and **React**, Filo scans your directories and automatically categorizes loose files into clean, structured folders in real time.

Whether your root drives are cluttered with downloaded installers, screenshots, documents, or old media, Filo organizes them effortlessly without sending a single byte of data off your machine.

---

## ✨ Features

- 🚀 **Lightning-Fast Scanning**: Powered by a high-performance Rust backend for rapid filesystem traversal and minimal CPU/memory overhead.
- 📂 **Intelligent Categorization**: Automatically groups loose files into neat, dedicated folders based on file extensions:
  - 🖼️ **Images**: `.jpg`, `.jpeg`, `.png`, `.gif`, `.webp`, `.svg`, `.ico`, `.tiff`
  - 🎥 **Videos**: `.mp4`, `.mkv`, `.avi`, `.mov`, `.wmv`, `.webm`, `.flv`
  - 📄 **Documents**: `.pdf`, `.doc`, `.docx`, `.ppt`, `.pptx`, `.xls`, `.xlsx`, `.txt`, `.rtf`, `.csv`
  - 🎵 **Music**: `.mp3`, `.wav`, `.aac`, `.ogg`, `.flac`, `.m4a`
  - 📦 **Archives**: `.zip`, `.rar`, `.7z`, `.tar`, `.gz`, `.iso`
  - 💻 **Code**: `.rs`, `.py`, `.js`, `.ts`, `.jsx`, `.tsx`, `.html`, `.css`, `.json`, `.xml`, `.cpp`, `.c`, `.java`, `.kt`, `.go`, `.php`
  - 📱 **Apps & Packages**: `.exe`, `.msi`, `.apk`, `.aab`, `.dmg`, `.pkg`, `.deb`, `.rpm`, `.appimage`
  - 📁 **Others**: Unrecognized or custom file types are safely sorted into an `Others` directory.
- ⚡ **Real-Time Progress**: Live, event-driven feedback from the Rust backend streams directly to the frontend interface as files are scanned and moved.
- 🌓 **Sleek Dark UI**: A polished, responsive interface designed with Tailwind CSS, featuring modern typography, glassmorphism aesthetics, and smooth animations.
- 🔒 **100% Local & Private**: All filesystem operations execute entirely offline on your local machine. No tracking, no analytics, no cloud requirements.

---

## 🛠️ Technology Stack

| Component | Technology | Description |
| :--- | :--- | :--- |
| **Backend / Desktop** | [Tauri v2](https://tauri.app/) + [Rust](https://www.rust-lang.org/) | High-performance desktop runtime & secure filesystem operations |
| **Frontend Framework** | [React 18](https://react.dev/) + [Vite](https://vitejs.dev/) | Fast, reactive user interface and instant dev server |
| **Styling & Icons** | [Tailwind CSS](https://tailwindcss.com/) + [Lucide Icons](https://lucide.dev/) | Modern utility-first CSS and clean vector iconography |

---

## 🚀 Getting Started

### Prerequisites

Ensure you have the following installed on your system:
- **[Node.js](https://nodejs.org/)** (v18 or higher)
- **[Rust & Cargo](https://www.rust-lang.org/tools/install)**
- **[Tauri v2 Dependencies](https://v2.tauri.app/start/prerequisites/)** (platform-specific build tools for Windows/macOS/Linux)

### Installation & Development

1. **Clone the repository** (or download the source code):
   ```bash
   git clone https://github.com/alias1506/Filo.git
   cd Filo
   ```

2. **Install frontend dependencies**:
   ```bash
   npm install
   ```

3. **Run the desktop app in development mode**:
   Using npm:
   ```bash
   npm run tauri dev
   ```
   Or using the Tauri CLI directly:
   ```bash
   tauri dev
   ```
   *This command starts the Vite development server and launches the Filo desktop application with hot-module reloading enabled.*

### Building for Production

To create an optimized, standalone executable installer for your operating system:

Using npm:
```bash
npm run tauri build
```

Or using the Tauri CLI directly:
```bash
tauri build
```

The compiled binaries and installers will be generated inside `src-tauri/target/release/bundle/`.

---

## 📖 How It Works

1. **Select a Drive**: Choose a target drive or directory from the intuitive top selector (defaults to your primary non-C storage drive or any drive you prefer).
2. **Analyze**: Click **Analyze** to perform a lightning-fast read-only scan of all loose files in the directory root.
3. **Review**: Inspect the breakdown of categorized files and see exactly how many items belong to Images, Videos, Documents, Archives, Code, Apps, and More.
4. **Organize**: Click **Organize Files** to instantly move files into their corresponding category folders. Sit back and watch your drive transform in real time!

---

## 🤝 Contributing

Contributions, issues, and feature requests are welcome! Feel free to check the issues page if you want to contribute to enhancing Filo.

---

## 📝 License

This project is licensed under the **MIT License** — see the [LICENSE](LICENSE) file for details.
