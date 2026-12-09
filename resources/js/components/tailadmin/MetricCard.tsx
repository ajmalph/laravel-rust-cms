// Adapted from TailAdmin React MetricCard (MIT). See LICENSE.md.
import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { panelClass } from './Controls';

const tones = {
    navy: 'bg-white/10 text-indigo-100 ring-white/15',
    emerald:
        'bg-emerald-50 text-emerald-700 ring-emerald-100 dark:bg-emerald-500/15 dark:text-emerald-300 dark:ring-emerald-500/20',
    amber: 'bg-amber-50 text-amber-800 ring-amber-100 dark:bg-amber-500/15 dark:text-amber-300 dark:ring-amber-500/20',
    indigo: 'bg-indigo-50 text-indigo-700 ring-indigo-100 dark:bg-indigo-500/15 dark:text-indigo-300 dark:ring-indigo-500/20',
} as const;

export default function MetricCard({
    icon,
    title,
    value,
    tone,
    href,
    action,
}: {
    icon: ReactNode;
    title: string;
    value: number;
    tone: keyof typeof tones;
    href: string;
    action: string;
}) {
    const featured = tone === 'navy';
    return (
        <div
            className={`flex min-w-0 flex-col rounded-2xl ${featured ? 'border border-[#243c65] bg-[#101e36] text-white shadow-sm' : panelClass}`}
        >
            <div className="flex flex-1 items-start justify-between gap-2 px-4 py-5 sm:px-5">
                <div className="min-w-0">
                    <dt
                        className={`text-sm leading-5 font-medium ${featured ? 'text-indigo-100' : 'text-slate-600 dark:text-slate-300'}`}
                    >
                        {title}
                    </dt>
                    <dd className="mt-2.5 text-3xl leading-none font-semibold tracking-tight wrap-break-word tabular-nums 2xl:text-4xl">
                        {value.toLocaleString('en')}
                    </dd>
                </div>
                <span
                    className={`grid size-10 shrink-0 place-items-center rounded-xl ring-1 ring-inset [&>svg]:size-5 ${tones[tone]}`}
                >
                    {icon}
                </span>
            </div>
            <Link
                href={href}
                className={`group flex min-h-11 items-center justify-between gap-2 rounded-b-2xl border-t px-4 py-2.5 text-sm font-medium transition-colors focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-brand-500 sm:px-5 ${featured ? 'border-white/10 text-indigo-100 hover:bg-white/10 hover:text-white' : 'border-slate-100 text-slate-700 hover:bg-slate-50 dark:border-slate-800 dark:text-slate-200 dark:hover:bg-slate-800/60'}`}
            >
                {action}
                <span
                    aria-hidden="true"
                    className="text-lg leading-none transition-transform motion-safe:group-hover:translate-x-0.5 rtl:-scale-x-100 rtl:motion-safe:group-hover:-translate-x-0.5"
                >
                    →
                </span>
            </Link>
        </div>
    );
}
