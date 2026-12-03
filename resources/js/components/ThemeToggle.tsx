import { MoonIcon, SunIcon } from '@/components/icons';
import { useTheme } from '@/lib/theme';

export default function ThemeToggle({ className = '', ...props }: { className?: string; role?: 'menuitem' }) {
    const { next, toggle } = useTheme();
    const NextIcon = next === 'dark' ? MoonIcon : SunIcon;

    return (
        <button type="button" {...props} className={`btn ${className}`} onClick={toggle}>
            <NextIcon />
            {next === 'dark' ? 'Dark theme' : 'Light theme'}
        </button>
    );
}
