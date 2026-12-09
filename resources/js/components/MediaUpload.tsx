import { useId, useRef, useState } from 'react';
import { inputClass } from './AdminAccess';

export interface UploadedMedia {
    id: number;
    original_name: string;
}

export default function MediaUpload({
    label,
    imageOnly = true,
    required = false,
    onUpload,
}: {
    label: string;
    imageOnly?: boolean;
    required?: boolean;
    onUpload: (media: UploadedMedia) => void;
}) {
    const id = useId();
    const inputRef = useRef<HTMLInputElement>(null);
    const [uploading, setUploading] = useState(false);
    const [error, setError] = useState('');

    async function upload(input: HTMLInputElement) {
        const file = input.files?.[0];
        setError('');
        if (!file) {
            input.setCustomValidity('');
            return;
        }
        const headers = new Headers({ Accept: 'application/json' });
        const token = document.cookie.split('; ').find((cookie) => cookie.startsWith('XSRF-TOKEN='));
        input.setCustomValidity('Wait for the file upload to finish.');
        setUploading(true);
        try {
            if (token) headers.set('X-XSRF-TOKEN', decodeURIComponent(token.slice('XSRF-TOKEN='.length)));
            const body = new FormData();
            body.set('file', file);
            const response = await fetch('/admin/media', { method: 'POST', headers, body });
            if (!response.ok) {
                const problem = (await response.json().catch(() => null)) as {
                    errors?: { file?: string | string[] };
                } | null;
                const detail = problem?.errors?.file;
                throw new Error(
                    (Array.isArray(detail) ? detail[0] : detail) || 'Upload failed. Choose the file again.',
                );
            }
            const media = (await response.json()) as UploadedMedia;
            if (!Number.isSafeInteger(media.id) || media.id <= 0)
                throw new Error('The upload did not return a media ID.');
            input.value = '';
            input.setCustomValidity('');
            onUpload(media);
        } catch (failure) {
            const message = failure instanceof Error ? failure.message : 'Upload failed. Choose the file again.';
            input.value = '';
            input.setCustomValidity(message);
            setError(message);
        } finally {
            setUploading(false);
        }
    }

    return (
        <div className="grid min-w-0 gap-1">
            <label htmlFor={id} className="text-sm font-medium">
                {label}
            </label>
            <input
                id={id}
                ref={inputRef}
                type="file"
                accept={
                    imageOnly
                        ? 'image/jpeg,image/png,image/webp,image/gif'
                        : '.jpg,.jpeg,.png,.webp,.gif,.pdf,.docx,.xlsx,.pptx,.mp4,.webm'
                }
                className={inputClass}
                required={required}
                aria-busy={uploading}
                aria-describedby={error ? `${id}-error` : undefined}
                onClick={(event) => {
                    if (uploading) event.preventDefault();
                }}
                onChange={(event) => {
                    if (!uploading) void upload(event.currentTarget);
                }}
            />
            {uploading && (
                <span role="status" className="text-sm">
                    Uploading…
                </span>
            )}
            {error && (
                <span id={`${id}-error`} role="alert" className="text-sm text-red-600 dark:text-red-400">
                    {error}{' '}
                    <button
                        type="button"
                        className="underline"
                        onClick={() => {
                            inputRef.current?.setCustomValidity('');
                            setError('');
                        }}
                    >
                        Dismiss
                    </button>
                </span>
            )}
        </div>
    );
}
