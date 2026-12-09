import { useEffect, useState } from 'react';

export function useAdminPreferences() {
    const [arabic, setArabic] = useState(false);
    const [theme, setTheme] = useState<'system' | 'light' | 'dark'>('system');

    useEffect(() => {
        const savedTheme = localStorage.getItem('cms.theme');
        if (savedTheme === 'light' || savedTheme === 'dark') setTheme(savedTheme);
        setArabic(localStorage.getItem('cms.language') === 'ar');
    }, []);

    function toggleLanguage() {
        localStorage.setItem('cms.language', arabic ? 'en' : 'ar');
        setArabic(!arabic);
    }

    function changeTheme(value: 'system' | 'light' | 'dark') {
        localStorage.setItem('cms.theme', value);
        setTheme(value);
    }

    return { arabic, theme, toggleLanguage, changeTheme };
}

export function AdminPreferences({
    arabic,
    theme,
    toggleLanguage,
    changeTheme,
}: ReturnType<typeof useAdminPreferences>) {
    return (
        <div className="flex flex-wrap items-center gap-2 text-sm">
            <button
                type="button"
                onClick={toggleLanguage}
                className="rounded-md border border-slate-300 px-2 py-1 dark:border-slate-700"
                lang={arabic ? 'en' : 'ar'}
            >
                {arabic ? 'English' : 'العربية'}
            </button>
            <select
                aria-label={arabic ? 'المظهر' : 'Color theme'}
                value={theme}
                onChange={(event) => {
                    const value = event.target.value;
                    if (value === 'light' || value === 'dark' || value === 'system') changeTheme(value);
                }}
                className="rounded-md border border-slate-300 px-2 py-1 dark:border-slate-700 dark:bg-slate-900"
            >
                <option value="system">{arabic ? 'النظام' : 'System'}</option>
                <option value="light">{arabic ? 'فاتح' : 'Light'}</option>
                <option value="dark">{arabic ? 'داكن' : 'Dark'}</option>
            </select>
        </div>
    );
}
