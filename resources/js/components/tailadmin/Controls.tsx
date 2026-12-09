// Adapted from TailAdmin React button, input, table, dropdown, and dialog. See LICENSE.md.
import { useId, useRef, type ComponentProps, type ReactNode } from 'react';
import { ChevronDownIcon, XIcon } from './Icons';

export const inputClass =
    'min-w-0 rounded-[10px] border border-gray-300 bg-white px-4 py-2.5 text-sm text-gray-800 shadow-theme-xs outline-none transition-colors placeholder:text-gray-400 focus:border-brand-300 focus:ring-3 focus:ring-brand-500/20 disabled:bg-gray-100 dark:border-gray-700 dark:bg-gray-900 dark:text-white/90 dark:disabled:bg-gray-800';
export const buttonClass =
    'inline-flex min-h-10 items-center justify-center gap-2 rounded-[10px] border border-transparent bg-brand-500 px-4 py-2 text-sm font-medium text-white shadow-theme-xs transition-colors hover:bg-brand-600 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-brand-500 disabled:opacity-50';
export const panelClass =
    'rounded-2xl border border-gray-200 bg-white shadow-theme-xs dark:border-gray-800 dark:bg-gray-900';

export function Button({
    className = '',
    variant = 'primary',
    ...props
}: ComponentProps<'button'> & { variant?: 'primary' | 'outline' | 'danger' }) {
    const styles =
        variant === 'primary'
            ? buttonClass
            : variant === 'outline'
              ? 'inline-flex min-h-10 items-center justify-center gap-2 rounded-[10px] border border-gray-300 px-3 py-2 text-sm font-medium shadow-theme-xs hover:bg-gray-100 focus-visible:outline-2 focus-visible:outline-brand-500 disabled:opacity-50 dark:border-gray-700 dark:hover:bg-gray-800'
              : 'inline-flex min-h-10 items-center justify-center rounded-[10px] bg-red-600 px-4 py-2 text-sm font-medium text-white hover:bg-red-700 focus-visible:outline-2 focus-visible:outline-red-600 disabled:opacity-50';
    return <button className={`${styles} ${className}`} {...props} />;
}

export function Table({ children, className = '', ...props }: ComponentProps<'table'>) {
    return (
        <div className={`overflow-x-auto ${panelClass}`}>
            <table
                className={`min-w-full text-sm [&_thead]:border-b [&_thead]:border-gray-100 [&_thead]:bg-gray-50 [&_thead]:text-gray-600 [&_tbody>tr]:border-gray-100 dark:[&_thead]:border-gray-800 dark:[&_thead]:bg-white/3 dark:[&_thead]:text-gray-300 dark:[&_tbody>tr]:border-gray-800 ${className}`}
                {...props}
            >
                {children}
            </table>
        </div>
    );
}

export function Dropdown({ label, children }: { label: ReactNode; children: ReactNode }) {
    const ref = useRef<HTMLDetailsElement>(null);
    return (
        <details
            ref={ref}
            className="group relative"
            onBlur={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget)) event.currentTarget.open = false;
            }}
            onKeyDown={(event) => {
                if (event.key === 'Escape' && ref.current?.open) {
                    event.preventDefault();
                    ref.current.open = false;
                    ref.current.querySelector('summary')?.focus();
                }
            }}
        >
            <summary className="flex min-h-10 cursor-pointer list-none items-center gap-2 rounded-[10px] border border-gray-300 px-3 py-2 text-sm font-medium hover:bg-gray-50 [&::-webkit-details-marker]:hidden dark:border-gray-700 dark:hover:bg-gray-800">
                {label}
                <ChevronDownIcon aria-hidden className="size-4 transition-transform group-open:rotate-180" />
            </summary>
            <div
                className={`absolute end-0 top-full z-40 mt-2 grid min-w-56 gap-2 p-3 text-sm ${panelClass} shadow-lg`}
            >
                {children}
            </div>
        </details>
    );
}

export function Modal({
    dialogRef,
    title,
    closeLabel = 'Close',
    children,
}: {
    dialogRef: React.RefObject<HTMLDialogElement | null>;
    title: string;
    closeLabel?: string;
    children: ReactNode;
}) {
    const titleId = useId();
    return (
        <dialog
            ref={dialogRef}
            aria-labelledby={titleId}
            className={`m-auto max-h-[85dvh] w-[min(92vw,38rem)] overflow-auto p-6 text-gray-900 backdrop:bg-[#101828]/65 backdrop:backdrop-blur-xs dark:text-gray-100 ${panelClass}`}
        >
            <div className="mb-4 flex items-start justify-between gap-4">
                <h2 id={titleId} className="text-xl font-semibold">
                    {title}
                </h2>
                <Button
                    type="button"
                    variant="outline"
                    aria-label={closeLabel}
                    onClick={() => dialogRef.current?.close()}
                >
                    <XIcon aria-hidden className="size-4" />
                </Button>
            </div>
            {children}
        </dialog>
    );
}

export function ConfirmButton({
    prompt,
    children,
    disabled,
    destructive = true,
}: {
    prompt: string;
    children: ReactNode;
    disabled?: boolean;
    destructive?: boolean;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    const trigger = useRef<HTMLButtonElement>(null);
    return (
        <>
            <button
                ref={trigger}
                type="button"
                disabled={disabled}
                className={
                    destructive
                        ? 'text-sm font-medium text-red-700 hover:underline disabled:opacity-50 dark:text-red-400'
                        : buttonClass
                }
                onClick={() => dialog.current?.showModal()}
            >
                {children}
            </button>
            <Modal dialogRef={dialog} title={prompt}>
                <div className="flex justify-end gap-2">
                    <Button type="button" variant="outline" autoFocus onClick={() => dialog.current?.close()}>
                        Cancel
                    </Button>
                    <Button
                        type="button"
                        variant={destructive ? 'danger' : 'primary'}
                        disabled={disabled}
                        onClick={() => {
                            dialog.current?.close();
                            trigger.current?.form?.requestSubmit();
                        }}
                    >
                        Confirm
                    </Button>
                </div>
            </Modal>
        </>
    );
}
