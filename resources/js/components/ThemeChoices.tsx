import { useTheme } from '@/lib/theme';

const options: { value: ThemeChoice; label: string }[] = [
    { value: 'system', label: 'System' },
    { value: 'light', label: 'Light' },
    { value: 'dark', label: 'Dark' },
];

export default function ThemeChoices() {
    const { choice, choose } = useTheme();

    return (
        <div role="group" aria-label="Theme" className="flex items-center gap-0.5 px-2.5 py-1.5">
            <span className="mr-auto text-[13px] font-medium">Theme</span>
            {options.map((option) => (
                <button
                    key={option.value}
                    type="button"
                    role="menuitemradio"
                    aria-checked={choice === option.value}
                    className={`btn px-2 py-1 text-xs ${choice === option.value ? 'is-on' : ''}`}
                    onClick={() => choose(option.value)}
                >
                    {option.label}
                </button>
            ))}
        </div>
    );
}
