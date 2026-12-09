// Adapted from TailAdmin React pagination (MIT). See LICENSE.md.
import { Link } from '@inertiajs/react';

export default function Pagination({
    label,
    page,
    next,
    url,
}: {
    label: string;
    page: number;
    next: boolean;
    url: (page: number) => string;
}) {
    if (page === 1 && !next) return null;
    const link =
        'rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm font-medium hover:bg-gray-100 focus-visible:outline-2 focus-visible:outline-brand-500 dark:border-gray-700 dark:bg-gray-900 dark:hover:bg-gray-800';
    return (
        <nav aria-label={label} className="flex items-center justify-center gap-2">
            {page > 1 && (
                <Link href={url(page - 1)} className={link} rel="prev">
                    Previous
                </Link>
            )}
            <span
                aria-current="page"
                className="rounded-lg bg-brand-500/10 px-3 py-2 text-sm font-medium text-blue-800 dark:text-blue-200"
            >
                Page {page}
            </span>
            {next && (
                <Link href={url(page + 1)} className={link} rel="next">
                    Next
                </Link>
            )}
        </nav>
    );
}
