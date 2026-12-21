# Architecture
React + TypeScript + Vite, Tailwind CSS, shadcn/ui where useful, Lucide, Zustand for temporary UI state and Zod for boundary validation. Tauri 2 shares a Rust application entry point across desktop and mobile. SQLite starts via the Tauri SQL plugin migration foundation. Native trusted operations will validate input, coordinate transactions and return typed responses. No raw SQL access is granted to the webview. Feature-level repository and backup operations remain future work; decide the trusted Rust SQLite access approach before implementing CRUD.

Keep UI presentation, domain behavior and persistence separate. Release builds bundle frontend resources locally. Platform-specific packaging and native tests require appropriate build hosts.
