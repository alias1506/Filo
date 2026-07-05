/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  darkMode: 'class',
  theme: {
    extend: {
      colors: {
        background: {
          light: '#F8F9FA',
          dark: '#121214',
        },
        surface: {
          light: '#FFFFFF',
          dark: '#1C1C1F',
        },
        border: {
          light: '#E2E8F0',
          dark: '#2D2D32',
        }
      },
      fontFamily: {
        sans: ['Inter', 'Outfit', 'sans-serif'],
      }
    },
  },
  plugins: [],
}
