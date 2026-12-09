import { Form, Head, Link } from '@inertiajs/react';
import { AdminAccess, inputClass } from '../../components/AdminAccess';
import { Button, panelClass } from '../../components/tailadmin/Controls';
import { DocIcon, CheckCircleIcon, LayerIcon, LayoutGridIcon, ClockIcon } from '../../components/tailadmin/Icons';
import MetricCard from '../../components/tailadmin/MetricCard';

interface Props {
    user: { name: string; email: string };
    statistics: Partial<Record<'content' | 'published' | 'drafts' | 'users', number>>;
    status?: string;
    permissions: string[];
    recent_posts: { id: number; title: string; status: string }[];
    recent_activity: { id: number; module: string; action: string }[];
}

const metrics = {
    content: { title: 'Total content', icon: LayerIcon, tone: 'navy', href: '/admin/posts', action: 'Browse content' },
    published: {
        title: 'Published content',
        icon: CheckCircleIcon,
        tone: 'emerald',
        href: '/admin/posts?status=published',
        action: 'View published',
    },
    drafts: {
        title: 'Draft content',
        icon: DocIcon,
        tone: 'amber',
        href: '/admin/posts?status=draft',
        action: 'View drafts',
    },
    users: { title: 'Admin users', icon: LayoutGridIcon, tone: 'indigo', href: '/admin/users', action: 'View users' },
} as const;

const statusStyles: Record<string, string> = {
    published: 'bg-emerald-50 text-emerald-800 dark:bg-emerald-500/15 dark:text-emerald-300',
    draft: 'bg-amber-50 text-amber-800 dark:bg-amber-500/15 dark:text-amber-300',
    scheduled: 'bg-indigo-50 text-indigo-800 dark:bg-indigo-500/15 dark:text-indigo-300',
};

export default function Dashboard({ user, statistics, status, permissions, recent_posts, recent_activity }: Props) {
    const visibleMetrics = (Object.keys(metrics) as (keyof typeof metrics)[]).filter(
        (metric) => statistics[metric] !== undefined,
    );
    const metricColumns =
        visibleMetrics.length === 4 ? 'xl:grid-cols-4' : visibleMetrics.length === 3 ? 'xl:grid-cols-3' : '';
    return (
        <AdminAccess title="Dashboard" permissions={permissions} status={status}>
            <Head title="Administration dashboard" />
            {visibleMetrics.length > 0 && (
                <dl
                    className={`grid gap-4 ${visibleMetrics.length > 1 ? 'sm:grid-cols-2' : 'sm:max-w-sm'} ${metricColumns}`}
                >
                    {visibleMetrics.map((metric) => {
                        const { icon: Icon, ...card } = metrics[metric];
                        return (
                            <MetricCard
                                key={metric}
                                icon={<Icon aria-hidden />}
                                value={statistics[metric] ?? 0}
                                {...card}
                            />
                        );
                    })}
                </dl>
            )}
            {(recent_posts.length > 0 || recent_activity.length > 0) && (
                <div className={`grid gap-4 ${recent_posts.length && recent_activity.length ? 'lg:grid-cols-2' : ''}`}>
                    {recent_posts.length > 0 && (
                        <section className={`min-w-0 ${panelClass}`}>
                            <header className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 px-5 py-4 dark:border-slate-800">
                                <h2 className="flex items-center gap-2 font-semibold">
                                    <DocIcon aria-hidden className="size-5 text-indigo-600 dark:text-indigo-300" />{' '}
                                    Recently updated content
                                </h2>
                                <Link
                                    href="/admin/posts"
                                    className="text-sm font-medium text-indigo-700 hover:underline dark:text-indigo-300"
                                >
                                    View all content
                                </Link>
                            </header>
                            <ul className="divide-y divide-slate-100 px-5 text-sm dark:divide-slate-800">
                                {recent_posts.map((post) => (
                                    <li
                                        key={post.id}
                                        className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 py-3"
                                    >
                                        <Link
                                            href={`/admin/posts/${post.id}`}
                                            className="min-w-0 flex-1 font-medium wrap-break-word hover:text-indigo-700 hover:underline dark:hover:text-indigo-300"
                                        >
                                            {post.title}
                                        </Link>
                                        <span
                                            className={`rounded-full px-2.5 py-1 text-xs font-medium capitalize ${statusStyles[post.status] ?? 'bg-slate-100 text-slate-700 dark:bg-slate-800 dark:text-slate-300'}`}
                                        >
                                            {post.status.replaceAll('_', ' ')}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        </section>
                    )}
                    {recent_activity.length > 0 && (
                        <section className={`min-w-0 ${panelClass}`}>
                            <header className="flex flex-wrap items-center justify-between gap-2 border-b border-slate-100 px-5 py-4 dark:border-slate-800">
                                <h2 className="flex items-center gap-2 font-semibold">
                                    <ClockIcon aria-hidden className="size-5 text-indigo-600 dark:text-indigo-300" />{' '}
                                    Recent activity
                                </h2>
                                <Link
                                    href="/admin/activity"
                                    className="text-sm font-medium text-indigo-700 hover:underline dark:text-indigo-300"
                                >
                                    View activity log
                                </Link>
                            </header>
                            <ul className="divide-y divide-slate-100 px-5 text-sm dark:divide-slate-800">
                                {recent_activity.map((entry) => (
                                    <li
                                        key={entry.id}
                                        className="flex flex-wrap items-center justify-between gap-x-3 gap-y-1 py-3"
                                    >
                                        <span className="font-medium capitalize">
                                            {entry.action.replaceAll('_', ' ')}
                                        </span>
                                        <span className="text-xs text-slate-600 capitalize dark:text-slate-400">
                                            {entry.module.replaceAll('_', ' ')}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        </section>
                    )}
                </div>
            )}
            <section
                id="account-security"
                className="scroll-mt-24 max-w-lg rounded-xl border border-slate-200 bg-white p-5 shadow-sm dark:border-slate-800 dark:bg-slate-900"
            >
                <h2 className="mb-1 text-lg font-semibold">Account security</h2>
                <p className="mb-4 text-sm text-slate-600 dark:text-slate-400">{user.email}</p>
                <Form
                    action="/admin/profile"
                    method="put"
                    className="mb-5 grid gap-2 border-b border-slate-200 pb-5 dark:border-slate-800"
                >
                    {({ errors, processing }) => (
                        <>
                            <label className="grid gap-1 text-sm">
                                Display name
                                <input required name="name" defaultValue={user.name} className={inputClass} />
                            </label>
                            {errors.name && (
                                <p role="alert" className="text-sm">
                                    {errors.name}
                                </p>
                            )}
                            <Button disabled={processing} className="w-fit">
                                Save profile
                            </Button>
                        </>
                    )}
                </Form>
                <Form action="/admin/password" method="post" className="grid gap-3">
                    {({ errors, processing }) => (
                        <>
                            {[
                                ['current_password', 'Current password', 'current-password'],
                                ['password', 'New password', 'new-password'],
                                ['password_confirmation', 'Confirm new password', 'new-password'],
                            ].map(([name, label, autocomplete]) => (
                                <label key={name} className="grid gap-1 text-sm">
                                    {label}
                                    <input
                                        required
                                        name={name}
                                        type="password"
                                        autoComplete={autocomplete}
                                        className={inputClass}
                                    />
                                </label>
                            ))}
                            {Object.entries(errors).map(([field, error]) => (
                                <p key={field} role="alert" className="text-sm text-red-600 dark:text-red-400">
                                    {error}
                                </p>
                            ))}
                            <Button disabled={processing} className="w-fit">
                                Change password
                            </Button>
                        </>
                    )}
                </Form>
                <Form
                    action="/admin/sessions/revoke-others"
                    method="post"
                    className="mt-5 grid gap-2 border-t border-slate-200 pt-5 dark:border-slate-800"
                >
                    {({ errors, processing }) => (
                        <>
                            <label className="grid gap-1 text-sm">
                                Confirm your password to sign out other devices
                                <input
                                    required
                                    type="password"
                                    name="current_password"
                                    autoComplete="current-password"
                                    className={inputClass}
                                />
                            </label>
                            {errors.current_password && (
                                <p role="alert" className="text-sm">
                                    {errors.current_password}
                                </p>
                            )}
                            <Button disabled={processing} className="w-fit">
                                Sign out other devices
                            </Button>
                        </>
                    )}
                </Form>
            </section>
        </AdminAccess>
    );
}
