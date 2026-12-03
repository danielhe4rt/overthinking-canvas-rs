type ThemeChoice = 'system' | 'light' | 'dark';

interface Window {
    ocTheme?: { choice: () => ThemeChoice; set: (choice: ThemeChoice) => void };
}
