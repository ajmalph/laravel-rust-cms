// Adapted from TailAdmin React AppLayout, AppHeader, and AppSidebar (MIT).
// See ../components/tailadmin/LICENSE.md.
import { Form, Link, router, usePage } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';
import { AdminPreferences, useAdminPreferences } from '../components/AdminPreferences';
import { Button, Dropdown, inputClass } from '../components/tailadmin/Controls';
import {
    CheckCircleIcon,
    ClockIcon,
    DocIcon,
    FileImageIcon,
    FolderIcon,
    GearIcon,
    LayerIcon,
    LayoutGridIcon,
    ListIcon,
    LogOutIcon,
    MenuTwoIcon,
    SearchIcon,
    XIcon,
} from '../components/tailadmin/Icons';

const groups = [
    {
        title: 'Workspace',
        arabic: 'مساحة العمل',
        links: [
            { path: '/admin', label: 'Dashboard', arabic: 'لوحة التحكم', icon: LayoutGridIcon },
            { path: '/admin/posts', label: 'Content', arabic: 'المحتوى', permission: 'posts.view', icon: DocIcon },
            {
                path: '/admin/post-types',
                label: 'Content types',
                arabic: 'أنواع المحتوى',
                permission: 'post_types.manage',
                icon: LayerIcon,
            },
            { path: '/admin/menus', label: 'Menus', arabic: 'القوائم', permission: 'menus.manage', icon: ListIcon },
            {
                path: '/admin/taxonomies',
                label: 'Taxonomies',
                arabic: 'التصنيفات',
                permission: 'taxonomies.manage',
                icon: FolderIcon,
            },
            {
                path: '/admin/media',
                label: 'Media',
                arabic: 'الوسائط',
                permission: 'media.manage',
                icon: FileImageIcon,
            },
        ],
    },
    {
        title: 'Administration',
        arabic: 'الإدارة',
        links: [
            {
                path: '/admin/users',
                label: 'Users',
                arabic: 'المستخدمون',
                permission: 'users.view',
                icon: LayoutGridIcon,
            },
            { path: '/admin/roles', label: 'Roles', arabic: 'الأدوار', permission: 'roles.manage', icon: LayerIcon },
            {
                path: '/admin/settings',
                label: 'Settings',
                arabic: 'الإعدادات',
                permission: 'settings.manage',
                icon: GearIcon,
            },
            {
                path: '/admin/activity',
                label: 'Activity log',
                arabic: 'سجل النشاط',
                permission: 'activity_logs.view',
                icon: ClockIcon,
            },
        ],
    },
];

export default function AdminLayout({
    title,
    permissions,
    status,
    children,
}: {
    title: string;
    permissions: string[];
    status?: string;
    children: ReactNode;
}) {
    const preferences = useAdminPreferences();
    const { arabic } = preferences;
    const path = usePage().url.split('?')[0];
    const [collapsed, setCollapsed] = useState(false);
    const [mobileOpen, setMobileOpen] = useState(false);
    const [pending, setPending] = useState(false);
    const [dismissed, setDismissed] = useState<string>();
    const brand = arabic ? 'إدارة المحتوى' : 'CMS Administration';
    const closeMenu = arabic ? 'إغلاق القائمة' : 'Close navigation';
    const matchedLink = groups.flatMap((group) => group.links).find((link) => link.path === path);
    const heading = arabic && matchedLink?.label === title ? matchedLink.arabic : title;

    useEffect(() => {
        const start = router.on('start', ({ detail }) => {
            if (detail.visit.method === 'get') setPending(true);
        });
        const finish = router.on('finish', () => setPending(false));
        return () => {
            start();
            finish();
        };
    }, []);

    useEffect(() => {
        if (!mobileOpen) return;
        const close = (event: KeyboardEvent) => {
            if (event.key === 'Escape') setMobileOpen(false);
        };
        window.addEventListener('keydown', close);
        return () => window.removeEventListener('keydown', close);
    }, [mobileOpen]);

    return (
        <div
            data-theme={preferences.theme}
            dir={arabic ? 'rtl' : 'ltr'}
            lang={arabic ? 'ar' : 'en'}
            className="flex min-h-screen bg-gray-50 text-gray-900 dark:bg-[#101828] dark:text-gray-100"
        >
            {mobileOpen && (
                <button
                    type="button"
                    aria-label={closeMenu}
                    onClick={() => setMobileOpen(false)}
                    className="fixed inset-0 z-30 bg-[#101828]/60 lg:hidden"
                />
            )}
            <aside
                id="cms-sidebar"
                className={`${mobileOpen ? 'flex' : 'hidden'} fixed inset-y-0 start-0 z-40 w-72 flex-col border-e border-white/10 bg-[#101e36] text-white lg:sticky lg:top-0 lg:flex lg:h-dvh lg:shrink-0 ${collapsed ? 'lg:w-20' : 'lg:w-72'}`}
            >
                <div className="flex min-h-19 items-center justify-between gap-2 border-b border-white/10 px-4">
                    <Link
                        href="/admin"
                        onClick={() => setMobileOpen(false)}
                        aria-label={brand}
                        className="flex min-w-0 items-center gap-3 font-semibold tracking-tight"
                    >
                        <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-brand-500 shadow-sm">
                            <LayoutGridIcon aria-hidden className="size-6" />
                        </span>
                        <span className={collapsed ? 'lg:sr-only' : ''}>{brand}</span>
                    </Link>
                    <button
                        type="button"
                        className="rounded-lg p-2 hover:bg-white/10 lg:hidden"
                        aria-label={closeMenu}
                        onClick={() => setMobileOpen(false)}
                    >
                        <XIcon aria-hidden />
                    </button>
                </div>
                <nav className="flex-1 overflow-y-auto px-3 py-5" aria-label={arabic ? 'الإدارة' : 'Administration'}>
                    {groups.map((group) => {
                        const items = group.links.filter(
                            (link) => !link.permission || permissions.includes(link.permission),
                        );
                        if (!items.length) return null;
                        return (
                            <section key={group.title} className="mb-6">
                                <h2
                                    className={`mb-2 px-3 text-xs font-medium tracking-wide text-slate-300 ${collapsed ? 'lg:sr-only' : ''}`}
                                >
                                    {arabic ? group.arabic : group.title}
                                </h2>
                                <ul className="space-y-1">
                                    {items.map(({ path: href, label, arabic: translated, icon: Icon }) => {
                                        const active =
                                            href === '/admin'
                                                ? path === href
                                                : path === href || path.startsWith(`${href}/`);
                                        return (
                                            <li key={href}>
                                                <Link
                                                    href={href}
                                                    title={arabic ? translated : label}
                                                    aria-current={active ? 'page' : undefined}
                                                    onClick={() => setMobileOpen(false)}
                                                    className={`flex min-h-11 items-center gap-3 rounded-lg px-3 text-sm font-medium transition-colors focus-visible:outline-2 focus-visible:outline-brand-300 ${active ? 'bg-brand-500/25 text-white' : 'text-slate-200 hover:bg-white/10 hover:text-white'} ${collapsed ? 'lg:justify-center' : ''}`}
                                                >
                                                    <Icon aria-hidden className="size-5 shrink-0" />
                                                    <span className={collapsed ? 'lg:sr-only' : ''}>
                                                        {arabic ? translated : label}
                                                    </span>
                                                </Link>
                                            </li>
                                        );
                                    })}
                                </ul>
                            </section>
                        );
                    })}
                </nav>
            </aside>

            <div className="min-w-0 flex-1">
                <header className="sticky top-0 z-20 flex min-h-19 items-center justify-between gap-3 border-b border-gray-200 bg-white/90 px-4 backdrop-blur sm:px-6 dark:border-gray-800 dark:bg-gray-900/90">
                    <div className="flex min-w-0 items-center gap-3">
                        <Button
                            variant="outline"
                            type="button"
                            aria-controls="cms-sidebar"
                            aria-label={arabic ? 'تبديل القائمة' : 'Toggle navigation'}
                            aria-expanded={mobileOpen}
                            className="lg:hidden"
                            onClick={() => setMobileOpen(!mobileOpen)}
                        >
                            <MenuTwoIcon aria-hidden className="size-5 rtl:-scale-x-100" />
                        </Button>
                        <Button
                            variant="outline"
                            type="button"
                            aria-controls="cms-sidebar"
                            aria-label={arabic ? 'تبديل القائمة' : 'Toggle navigation'}
                            aria-expanded={!collapsed}
                            className="hidden lg:inline-flex"
                            onClick={() => setCollapsed(!collapsed)}
                        >
                            <MenuTwoIcon aria-hidden className="size-5 rtl:-scale-x-100" />
                        </Button>
                        <span className="truncate text-sm font-semibold sm:hidden">{brand}</span>
                        {permissions.includes('posts.view') && (
                            <Form action="/admin/posts" method="get" className="relative hidden sm:block">
                                <SearchIcon
                                    aria-hidden
                                    className="pointer-events-none absolute start-3 top-1/2 size-5 -translate-y-1/2 text-gray-400"
                                />
                                <input
                                    type="search"
                                    name="search"
                                    aria-label={arabic ? 'بحث في المحتوى' : 'Search content'}
                                    placeholder={arabic ? 'بحث في المحتوى' : 'Search content'}
                                    className={`${inputClass} w-48 ps-10 xl:w-72`}
                                />
                            </Form>
                        )}
                    </div>
                    <Dropdown label={arabic ? 'الحساب' : 'Account'}>
                        <Link
                            href="/admin#account-security"
                            className="rounded-lg px-2 py-2 hover:bg-gray-100 dark:hover:bg-gray-800"
                        >
                            {arabic ? 'أمان الحساب' : 'Account security'}
                        </Link>
                        <AdminPreferences {...preferences} />
                        <Form
                            action="/admin/logout"
                            method="post"
                            className="border-t border-gray-200 pt-2 dark:border-gray-800"
                        >
                            {({ processing }) => (
                                <Button disabled={processing} variant="outline" className="w-full">
                                    <LogOutIcon aria-hidden className="size-4" />
                                    {arabic ? 'تسجيل الخروج' : 'Sign out'}
                                </Button>
                            )}
                        </Form>
                    </Dropdown>
                </header>
                <main
                    aria-busy={pending}
                    className="mx-auto grid w-full max-w-screen-2xl content-start gap-5 p-4 md:p-6"
                >
                    <div className="flex flex-wrap items-center justify-between gap-2">
                        <h1 className="text-2xl font-semibold tracking-tight">{heading}</h1>
                        <nav
                            aria-label={arabic ? 'مسار التنقل' : 'Breadcrumb'}
                            className="text-sm text-gray-500 dark:text-gray-400"
                        >
                            <Link href="/admin" className="hover:underline">
                                {arabic ? 'الإدارة' : 'Administration'}
                            </Link>{' '}
                            /{' '}
                            <span aria-current="page" className="text-gray-800 dark:text-gray-100">
                                {heading}
                            </span>
                        </nav>
                    </div>
                    {status && status !== dismissed && (
                        <div
                            role="status"
                            className="fixed end-4 top-22 z-30 flex max-w-[calc(100%-2rem)] items-center gap-3 rounded-xl bg-[#101e36] p-3 text-sm text-white shadow-lg"
                        >
                            <CheckCircleIcon aria-hidden className="size-5 shrink-0 text-emerald-300" />
                            <span>{status}</span>
                            <button
                                type="button"
                                aria-label={arabic ? 'إغلاق' : 'Dismiss'}
                                onClick={() => setDismissed(status)}
                                className="rounded p-1 hover:bg-white/10"
                            >
                                <XIcon aria-hidden className="size-4" />
                            </button>
                        </div>
                    )}
                    {pending && (
                        <div
                            role="status"
                            aria-label={arabic ? 'جار التحميل' : 'Loading'}
                            className="h-1 animate-pulse rounded bg-brand-500/60"
                        />
                    )}
                    {children}
                </main>
            </div>
        </div>
    );
}
