import Pagination from '../../components/tailadmin/Pagination';
import { ConfirmButton } from '../../components/tailadmin/Controls';
import { Form, Head } from '@inertiajs/react';
import { useState } from 'react';
import { AdminAccess, buttonClass, inputClass } from '../../components/AdminAccess';

export interface MediaItem {
    id: number;
    original_name: string;
    mime_type: string;
    file_size: number;
    alt_text?: string;
}

export default function Media({
    media,
    permissions,
    search,
    category,
    page,
    next,
    status,
}: {
    media: MediaItem[];
    permissions: string[];
    search: string;
    category: string;
    page: number;
    next: boolean;
    status?: string;
}) {
    const [grid, setGrid] = useState(true);
    const url = (number: number) => `/admin/media?${new URLSearchParams({ search, category, page: String(number) })}`;
    return (
        <AdminAccess title="Media library" permissions={permissions} status={status}>
            <Head title="Media library" />
            <Form action="/admin/media" method="get" className="flex flex-wrap gap-2">
                <input
                    name="search"
                    aria-label="Search media"
                    placeholder="Search media"
                    defaultValue={search}
                    className={inputClass}
                />
                <select name="category" aria-label="Media type" defaultValue={category} className={inputClass}>
                    <option value="">All types</option>
                    <option value="image">Images</option>
                    <option value="video">Videos</option>
                    <option value="application">Documents</option>
                </select>
                <button className={buttonClass}>Apply filters</button>
                <button type="button" className={inputClass} onClick={() => setGrid(!grid)}>
                    {grid ? 'List view' : 'Grid view'}
                </button>
            </Form>
            <details className="rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900">
                <summary>Upload a file</summary>
                <Form action="/admin/media" method="post" resetOnSuccess className="mt-4 grid max-w-lg gap-2">
                    {({ errors, processing, progress }) => (
                        <>
                            <input
                                required
                                aria-label="Choose a file"
                                name="file"
                                type="file"
                                accept=".jpg,.jpeg,.png,.webp,.gif,.pdf,.docx,.xlsx,.pptx,.mp4,.webm"
                            />
                            <input
                                name="alt_text"
                                aria-label="Alternative text"
                                placeholder="Alternative text"
                                className={inputClass}
                            />
                            <input
                                name="alt_text_ar"
                                aria-label="Arabic alternative text"
                                placeholder="النص البديل"
                                dir="rtl"
                                className={inputClass}
                            />
                            {progress && (
                                <progress value={progress.percentage} max="100" aria-label="Upload progress" />
                            )}
                            {Object.values(errors).map((error, index) => (
                                <p role="alert" key={index}>
                                    {error}
                                </p>
                            ))}
                            <button disabled={processing} className={buttonClass}>
                                Upload
                            </button>
                        </>
                    )}
                </Form>
            </details>
            {media.length === 0 && <p>No files found.</p>}
            <ul className={grid ? 'grid gap-4 sm:grid-cols-2 lg:grid-cols-3' : 'grid gap-2'}>
                {media.map((item) => (
                    <li
                        className="grid gap-2 rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900"
                        key={item.id}
                    >
                        <a href={`/admin/media/${item.id}`} className="grid gap-2 text-indigo-700 dark:text-indigo-400">
                            {grid && item.mime_type.startsWith('image/') && (
                                <img
                                    src={`/admin/media/${item.id}/thumbnail`}
                                    alt={item.alt_text ?? ''}
                                    loading="lazy"
                                    className="aspect-video w-full rounded-md object-cover"
                                />
                            )}
                            <span className="break-all">{item.original_name}</span>
                        </a>
                        <p className="text-sm text-slate-500">
                            ID {item.id} · {Math.ceil(item.file_size / 1024)} KB
                        </p>
                        <Form action={`/admin/media/${item.id}`} method="delete">
                            {({ errors, processing }) => (
                                <>
                                    <ConfirmButton prompt={'Delete this file?'} disabled={processing}>
                                        Delete
                                    </ConfirmButton>
                                    {errors.file && (
                                        <p role="alert" className="text-sm">
                                            {errors.file}
                                        </p>
                                    )}
                                </>
                            )}
                        </Form>
                    </li>
                ))}
            </ul>
            <Pagination label="Media pages" page={page} next={next} url={url} />
        </AdminAccess>
    );
}
