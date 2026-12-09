// Form controls adapted from TailAdmin React sign-in (MIT).
import { Form, Head, Link } from '@inertiajs/react';
import { useState } from 'react';
import { AdminPreferences, useAdminPreferences } from '../../components/AdminPreferences';
import { Button, inputClass } from '../../components/tailadmin/Controls';
import { CheckCircleIcon, LayoutGridIcon } from '../../components/tailadmin/Icons';

interface Props {
    mode?: 'forgot' | 'reset';
    email?: string;
    token?: string;
    status?: string;
}

const copy = {
    login: {
        title: ['Sign in', 'تسجيل الدخول'],
        description: [
            'Use your administrator email to access the CMS.',
            'استخدم بريدك الإلكتروني الإداري للدخول إلى نظام إدارة المحتوى.',
        ],
        submit: ['Sign in', 'تسجيل الدخول'],
    },
    'forgot-password': {
        title: ['Reset your password', 'إعادة تعيين كلمة المرور'],
        description: [
            'Enter your email to receive a password reset link.',
            'أدخل بريدك الإلكتروني لتلقي رابط إعادة تعيين كلمة المرور.',
        ],
        submit: ['Send reset link', 'إرسال رابط الاستعادة'],
    },
    'reset-password': {
        title: ['Choose a new password', 'اختر كلمة مرور جديدة'],
        description: [
            'Enter and confirm the new password for your account.',
            'أدخل كلمة المرور الجديدة لحسابك وأكدها.',
        ],
        submit: ['Save password', 'حفظ كلمة المرور'],
    },
} as const;

export default function SignIn({ mode, email, token, status }: Props) {
    const preferences = useAdminPreferences();
    const { arabic } = preferences;
    const lang = arabic ? 1 : 0;
    const action = mode === 'forgot' ? 'forgot-password' : mode === 'reset' ? 'reset-password' : 'login';
    const screen = copy[action];
    const title = screen.title[lang];
    const brand = arabic ? 'إدارة المحتوى' : 'CMS Administration';

    return (
        <main
            data-theme={preferences.theme}
            dir={arabic ? 'rtl' : 'ltr'}
            lang={arabic ? 'ar' : 'en'}
            className="min-h-dvh bg-[#f7f8fc] px-4 py-5 text-slate-900 sm:px-8 lg:grid lg:grid-cols-[minmax(20rem,0.85fr)_minmax(0,1.15fr)] lg:gap-6 lg:p-6 dark:bg-[#0c1424] dark:text-slate-100"
        >
            <Head title={title} />
            <aside className="relative isolate hidden min-h-full flex-col overflow-hidden rounded-[28px] border border-white/10 bg-[#101e36] p-10 text-white lg:flex xl:p-14">
                <div
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-0 -z-10 bg-[radial-gradient(ellipse_at_bottom_right,#2c3d88_0%,transparent_60%)] rtl:-scale-x-100"
                />
                <div
                    aria-hidden="true"
                    className="pointer-events-none absolute -end-38 -bottom-52 -z-10 size-150 rounded-full border border-white/10 shadow-[0_0_0_48px_rgb(255_255_255/0.04),0_0_0_96px_rgb(255_255_255/0.025)]"
                />
                <div className="flex items-center gap-3">
                    <BrandMark />
                    <span className="text-lg font-semibold tracking-tight">{brand}</span>
                </div>
                <div className="my-auto max-w-md py-16">
                    <p className="text-5xl leading-[1.12] font-semibold tracking-[-0.045em] text-balance xl:text-6xl">
                        {arabic ? 'مساحة عمل لإدارة المحتوى' : 'Your content workspace'}
                    </p>
                </div>
            </aside>

            <section
                aria-labelledby="auth-title"
                className="mx-auto flex min-h-[calc(100dvh-2.5rem)] w-full max-w-4xl flex-col lg:min-h-[calc(100dvh-3rem)]"
            >
                <header className="flex min-h-12 flex-wrap items-center justify-between gap-3 lg:justify-end lg:px-4">
                    <div className="flex items-center gap-2 text-sm font-semibold lg:hidden">
                        <BrandMark />
                        {brand}
                    </div>
                    <AdminPreferences {...preferences} />
                </header>
                <div className="flex flex-1 items-center justify-center py-10 sm:py-14">
                    <div className="w-full max-w-[28rem] rounded-3xl border border-slate-200/80 bg-white px-5 py-8 shadow-[0_16px_60px_-45px_rgb(15_23_42/0.42)] sm:px-9 sm:py-10 dark:border-slate-800 dark:bg-[#111d30]">
                        <h1 id="auth-title" className="text-3xl font-semibold tracking-tight sm:text-4xl">
                            {title}
                        </h1>
                        <p className="mt-2 text-sm leading-6 text-slate-600 dark:text-slate-300">
                            {screen.description[lang]}
                        </p>

                        {status && (
                            <div
                                role="status"
                                className="mt-5 flex gap-2 rounded-xl border border-emerald-200 bg-emerald-50 p-3 text-sm text-emerald-900 dark:border-emerald-900 dark:bg-emerald-950/50 dark:text-emerald-100"
                            >
                                <CheckCircleIcon aria-hidden className="size-5 shrink-0" />
                                <span>{status}</span>
                            </div>
                        )}

                        <Form key={action} action={`/admin/${action}`} method="post" className="mt-7 grid gap-5">
                            {({ errors, processing }) => (
                                <>
                                    {mode === 'reset' && <input type="hidden" name="token" value={token} />}
                                    <div className="grid gap-2">
                                        <label htmlFor="auth-email" className="text-sm font-medium">
                                            {arabic ? 'البريد الإلكتروني' : 'Email address'}
                                        </label>
                                        <input
                                            id="auth-email"
                                            name="email"
                                            type="email"
                                            dir="ltr"
                                            defaultValue={email}
                                            readOnly={mode === 'reset'}
                                            required
                                            autoComplete="username"
                                            aria-invalid={!!errors.email}
                                            aria-describedby={errors.email ? 'auth-email-error' : undefined}
                                            className={`${inputClass} min-h-12 w-full aria-invalid:border-red-500`}
                                        />
                                        <FieldError id="auth-email-error" message={errors.email} />
                                    </div>
                                    {mode !== 'forgot' && (
                                        <PasswordField
                                            name="password"
                                            arabic={arabic}
                                            label={arabic ? 'كلمة المرور' : 'Password'}
                                            error={errors.password}
                                            autoComplete={mode === 'reset' ? 'new-password' : 'current-password'}
                                            recovery={action === 'login'}
                                        />
                                    )}
                                    {mode === 'reset' && (
                                        <PasswordField
                                            name="password_confirmation"
                                            arabic={arabic}
                                            label={arabic ? 'تأكيد كلمة المرور' : 'Confirm password'}
                                            error={errors.password_confirmation}
                                            autoComplete="new-password"
                                        />
                                    )}
                                    {Object.entries(errors)
                                        .filter(
                                            ([field]) =>
                                                !['email', 'password', 'password_confirmation'].includes(field),
                                        )
                                        .map(([field, error]) => (
                                            <FieldError key={field} id={`auth-${field}-error`} message={error} />
                                        ))}
                                    <Button
                                        disabled={processing}
                                        aria-busy={processing}
                                        className="mt-1 min-h-12 w-full"
                                    >
                                        {processing ? (arabic ? 'جارٍ الإرسال…' : 'Submitting…') : screen.submit[lang]}
                                    </Button>
                                </>
                            )}
                        </Form>

                        {mode && (
                            <div className="mt-6 border-t border-slate-200 pt-5 text-center text-sm dark:border-slate-800">
                                <Link
                                    href="/admin/login"
                                    className="font-semibold text-indigo-700 hover:underline dark:text-indigo-300"
                                >
                                    {arabic ? 'العودة إلى تسجيل الدخول' : 'Back to sign in'}
                                </Link>
                            </div>
                        )}
                    </div>
                </div>
            </section>
        </main>
    );
}

function BrandMark() {
    return (
        <span className="grid size-10 shrink-0 place-items-center rounded-xl bg-brand-500 text-white">
            <LayoutGridIcon aria-hidden className="size-5" />
        </span>
    );
}

function PasswordField({
    name,
    label,
    arabic,
    error,
    autoComplete,
    recovery = false,
}: {
    name: string;
    label: string;
    arabic: boolean;
    error?: string;
    autoComplete: 'current-password' | 'new-password';
    recovery?: boolean;
}) {
    const [visible, setVisible] = useState(false);
    const id = `auth-${name}`;
    const conceal = arabic ? 'إخفاء' : 'Hide';
    const reveal = arabic ? 'إظهار' : 'Show';

    return (
        <div className="grid gap-2">
            <div className="flex flex-wrap items-baseline justify-between gap-2 text-sm">
                <label htmlFor={id} className="font-medium">
                    {label}
                </label>
                {recovery && (
                    <Link
                        href="/admin/forgot-password"
                        className="font-semibold text-indigo-700 hover:underline dark:text-indigo-300"
                    >
                        {arabic ? 'نسيت كلمة المرور؟' : 'Forgot password?'}
                    </Link>
                )}
            </div>
            <div className="relative">
                <input
                    id={id}
                    name={name}
                    type={visible ? 'text' : 'password'}
                    required
                    autoComplete={autoComplete}
                    aria-invalid={!!error}
                    aria-describedby={error ? `${id}-error` : undefined}
                    className={`${inputClass} min-h-12 w-full pe-20 aria-invalid:border-red-500`}
                />
                <button
                    type="button"
                    aria-controls={id}
                    onClick={() => setVisible(!visible)}
                    className="absolute inset-y-1 end-1 rounded-lg px-3 text-sm font-medium text-slate-600 hover:bg-slate-100 focus-visible:outline-2 focus-visible:outline-brand-500 dark:text-slate-300 dark:hover:bg-slate-800"
                >
                    {visible ? conceal : reveal}
                </button>
            </div>
            <FieldError id={`${id}-error`} message={error} />
        </div>
    );
}

function FieldError({ id, message }: { id: string; message?: string }) {
    return message ? (
        <p id={id} role="alert" className="text-sm text-red-700 dark:text-red-400">
            {message}
        </p>
    ) : null;
}
