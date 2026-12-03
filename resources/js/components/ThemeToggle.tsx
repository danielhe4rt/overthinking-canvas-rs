import { MoonIcon, SunIcon } from '@/components/icons';
import { useTheme } from '@/lib/theme';

export default function ThemeToggle() {
    const { dark, choose } = useTheme();
    const NextIcon = dark ? SunIcon : MoonIcon;

    return (
        <button type="button" className="btn px-2.5" onClick={() => choose(dark ? 'light' : 'dark')}>
            <NextIcon />
            <span className="max-md:sr-only">{dark ? 'Light theme' : 'Dark theme'}</span>
        </button>
    );
}
