import RichTextEditor from '../../components/RichTextEditor';
import MediaUpload, { type UploadedMedia } from '../../components/MediaUpload';
import { ConfirmButton, Modal } from '../../components/tailadmin/Controls';
import { Form, Head } from '@inertiajs/react';
import { useRef, useState } from 'react';
import { AdminAccess, buttonClass, inputClass } from '../../components/AdminAccess';
import { statuses, type ContentType, type Field } from './Posts';

interface Post {
    id: number;
    post_type: string;
    title: string;
    title_ar?: string;
    slug: string;
    slug_ar?: string;
    excerpt?: string;
    excerpt_ar?: string;
    content?: string;
    content_ar?: string;
    status: string;
    visibility: string;
    published_at?: string;
    deleted_at?: string;
    parent_id?: number;
    featured_image_id?: number;
    term_ids: number[];
    metadata: Record<string, unknown>;
}

export default function PostEditor({
    post,
    types,
    permissions,
    kind,
    status,
    terms,
    media,
    revisions,
    preview_html,
}: {
    post: Post | null;
    types: ContentType[];
    permissions: string[];
    kind?: string;
    status?: string;
    terms: { id: number; name: string; taxonomy: string; post_types: string[] }[];
    media: { id: number; original_name: string }[];
    revisions: { id: number; title: string; status: string; created_at: string }[];
    preview_html?: string;
}) {
    const [typeName, setTypeName] = useState(
        post?.post_type ?? (types.some(({ name }) => name === kind) ? kind : types[0]?.name),
    );
    const [selectedTerms, setSelectedTerms] = useState(post?.term_ids ?? []);
    const [preview, setPreview] = useState(false);
    const type = types.find(({ name }) => name === typeName);
    const path = post ? `/admin/posts/${post.id}` : '/admin/posts';
    const editable = !post?.deleted_at && permissions.includes(post ? 'posts.update' : 'posts.create');
    const canPublish = permissions.includes('posts.publish');
    const title = post?.title ?? 'Create content';

    return (
        <AdminAccess title={title} permissions={permissions} status={status}>
            <Head title={title} />
            <Form
                action={path}
                method={post ? 'put' : 'post'}
                transform={(data) => {
                    const metadata = Object.fromEntries(
                        (type?.fields ?? []).flatMap((field) => {
                            const names = field.is_translatable
                                ? [field.field_key, `${field.field_key}_ar`]
                                : [field.field_key];
                            return names.map((name) => [name, fieldValue(field, data[`meta_${name}`])]);
                        }),
                    );
                    const publish = String(data.published_at ?? '');
                    return {
                        ...data,
                        post_type: typeName,
                        metadata,
                        published_at: publish ? new Date(publish).toISOString() : null,
                        parent_id: data.parent_id ? Number(data.parent_id) : null,
                        featured_image_id: data.featured_image_id ? Number(data.featured_image_id) : null,
                        term_ids: selectedTerms,
                    };
                }}
                className="grid gap-4 rounded-2xl border border-gray-200 bg-white p-5 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900"
            >
                {({ errors, processing }) => (
                    <>
                        <fieldset disabled={!editable} className="grid gap-4">
                            <label className="grid gap-1">
                                Content type
                                <select
                                    value={typeName}
                                    disabled={!!post}
                                    onChange={(event) => {
                                        setTypeName(event.target.value);
                                        setSelectedTerms([]);
                                    }}
                                    className={inputClass}
                                >
                                    {types.map(({ name, label }) => (
                                        <option key={name} value={name}>
                                            {label}
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <div className="grid gap-4 md:grid-cols-2">
                                {(['', '_ar'] as const).map((suffix) => (
                                    <fieldset
                                        key={suffix}
                                        lang={suffix ? 'ar' : 'en'}
                                        dir={suffix ? 'rtl' : 'ltr'}
                                        className="grid gap-3"
                                    >
                                        <legend className="mb-2 text-lg font-semibold">
                                            {suffix ? 'العربية' : 'English'}
                                        </legend>
                                        <label className="grid gap-1">
                                            {suffix ? 'العنوان' : 'Title'}
                                            <input
                                                name={`title${suffix}`}
                                                required={!suffix}
                                                defaultValue={post?.[`title${suffix}`]}
                                                className={inputClass}
                                            />
                                        </label>
                                        <label className="grid gap-1">
                                            {suffix ? 'الرابط المختصر' : 'Slug'}
                                            <input
                                                name={`slug${suffix}`}
                                                required={!suffix}
                                                defaultValue={post?.[`slug${suffix}`]}
                                                className={inputClass}
                                            />
                                        </label>
                                        <label className="grid gap-1">
                                            {suffix ? 'الملخص' : 'Excerpt'}
                                            <textarea
                                                name={`excerpt${suffix}`}
                                                defaultValue={post?.[`excerpt${suffix}`]}
                                                className={inputClass}
                                            />
                                        </label>
                                        <RichTextEditor
                                            label={suffix ? 'المحتوى' : 'Content'}
                                            name={`content${suffix}`}
                                            value={post?.[`content${suffix}`] ?? ''}
                                            arabic={!!suffix}
                                            disabled={!editable || processing}
                                        />
                                    </fieldset>
                                ))}
                            </div>
                            <div className="grid gap-4 md:grid-cols-3">
                                <label className="grid gap-1">
                                    Status
                                    <select name="status" defaultValue={post?.status ?? 'draft'} className={inputClass}>
                                        {statuses
                                            .filter(
                                                (value) =>
                                                    canPublish ||
                                                    !['published', 'scheduled'].includes(value) ||
                                                    value === post?.status,
                                            )
                                            .map((value) => (
                                                <option key={value} value={value}>
                                                    {value.replaceAll('_', ' ')}
                                                </option>
                                            ))}
                                    </select>
                                </label>
                                <label className="grid gap-1">
                                    Visibility
                                    <select
                                        name="visibility"
                                        defaultValue={post?.visibility ?? 'public'}
                                        className={inputClass}
                                    >
                                        <option value="public">Public</option>
                                        <option value="private">Private</option>
                                    </select>
                                </label>
                                <label className="grid gap-1">
                                    Publication time (local)
                                    <input
                                        type="datetime-local"
                                        name="published_at"
                                        defaultValue={post?.published_at ? localDate(post.published_at) : ''}
                                        className={inputClass}
                                    />
                                </label>
                            </div>
                            {type?.is_hierarchical && (
                                <label className="grid gap-1">
                                    Parent content ID
                                    <input
                                        type="number"
                                        min="1"
                                        name="parent_id"
                                        defaultValue={post?.parent_id}
                                        className={inputClass}
                                    />
                                </label>
                            )}
                            {permissions.includes('media.manage') ? (
                                <FeaturedImagePicker media={media} initial={post?.featured_image_id} />
                            ) : (
                                <input type="hidden" name="featured_image_id" value={post?.featured_image_id ?? ''} />
                            )}
                            {terms.some((term) => term.post_types.includes(typeName ?? '')) && (
                                <fieldset className="flex flex-wrap gap-3">
                                    <legend className="mb-2 font-medium">Taxonomy terms</legend>
                                    {terms
                                        .filter((term) => term.post_types.includes(typeName ?? ''))
                                        .map((term) => (
                                            <label key={term.id} className="flex gap-2 text-sm">
                                                <input
                                                    type="checkbox"
                                                    checked={selectedTerms.includes(term.id)}
                                                    onChange={(event) =>
                                                        setSelectedTerms(
                                                            event.target.checked
                                                                ? [...selectedTerms, term.id]
                                                                : selectedTerms.filter((id) => id !== term.id),
                                                        )
                                                    }
                                                />
                                                {term.taxonomy} · {term.name}
                                            </label>
                                        ))}
                                </fieldset>
                            )}
                            <div key={typeName} className="grid gap-3 sm:grid-cols-2">
                                {type?.fields.flatMap((field) => {
                                    const keys = field.is_translatable
                                        ? [field.field_key, `${field.field_key}_ar`]
                                        : [field.field_key];
                                    return keys.map((key) => (
                                        <MetadataInput
                                            key={key}
                                            field={field}
                                            name={key}
                                            value={post?.metadata[key] ?? field.default_value}
                                            canUpload={permissions.includes('media.manage')}
                                            disabled={!editable || processing}
                                        />
                                    ));
                                })}
                            </div>
                        </fieldset>
                        {Object.values(errors).map((error, index) => (
                            <p role="alert" key={index}>
                                {error}
                            </p>
                        ))}
                        <div className="flex gap-3">
                            {editable && (
                                <button disabled={processing} className={buttonClass}>
                                    Save content
                                </button>
                            )}
                            {post && (
                                <button type="button" className={inputClass} onClick={() => setPreview(!preview)}>
                                    {preview ? 'Close preview' : 'Preview saved content'}
                                </button>
                            )}
                        </div>
                    </>
                )}
            </Form>
            {preview && (
                <article
                    className="whitespace-pre-wrap rounded-lg bg-white p-5 dark:bg-slate-900"
                    dangerouslySetInnerHTML={{ __html: preview_html ?? '' }}
                />
            )}
            {post && !post.deleted_at && permissions.includes('posts.create') && (
                <Form action={`${path}/duplicate`} method="post">
                    <button className={inputClass}>Duplicate as draft</button>
                </Form>
            )}
            {post && revisions.length > 0 && (
                <section className="grid gap-3 rounded-2xl border border-gray-200 bg-white p-5 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900">
                    <h2 className="text-xl font-semibold">Revision history</h2>
                    {revisions.map((revision) => (
                        <div className="flex flex-wrap items-center gap-3 text-sm" key={revision.id}>
                            <span>
                                {revision.created_at.slice(0, 19).replace('T', ' ')} · {revision.title} ·{' '}
                                {revision.status}
                            </span>
                            {editable && (
                                <Form action={`${path}/revisions/${revision.id}/restore`} method="post">
                                    {({ errors, processing }) => (
                                        <>
                                            <ConfirmButton
                                                prompt={'Restore this revision?'}
                                                disabled={processing}
                                                destructive={false}
                                            >
                                                Restore
                                            </ConfirmButton>
                                            {Object.values(errors).map((error, index) => (
                                                <p role="alert" key={index}>
                                                    {error}
                                                </p>
                                            ))}
                                        </>
                                    )}
                                </Form>
                            )}
                        </div>
                    ))}
                </section>
            )}
            {post && permissions.includes('posts.delete') && (
                <Form action={post.deleted_at ? `${path}/restore` : path} method={post.deleted_at ? 'post' : 'delete'}>
                    {post.deleted_at ? (
                        <button className={inputClass}>Restore content</button>
                    ) : (
                        <ConfirmButton prompt="Move this content to trash?">Move to trash</ConfirmButton>
                    )}
                </Form>
            )}
        </AdminAccess>
    );
}

function FeaturedImagePicker({ media, initial }: { media: { id: number; original_name: string }[]; initial?: number }) {
    const dialog = useRef<HTMLDialogElement>(null);
    const [selected, setSelected] = useState(initial);
    const [search, setSearch] = useState('');
    const [uploaded, setUploaded] = useState<UploadedMedia>();
    const image = uploaded?.id === selected ? uploaded : media.find(({ id }) => id === selected);
    const matches = media.filter(({ original_name }) => original_name.toLowerCase().includes(search.toLowerCase()));
    return (
        <div className="grid gap-2">
            <MediaUpload
                label="Upload featured image"
                onUpload={(image) => {
                    setUploaded(image);
                    setSelected(image.id);
                }}
            />
            <input type="hidden" name="featured_image_id" value={selected ?? ''} />
            {selected && (
                <img src={`/admin/media/${selected}`} alt="" className="aspect-video w-48 rounded-md object-cover" />
            )}
            <div className="flex items-center gap-3">
                <button type="button" className={inputClass} onClick={() => dialog.current?.showModal()}>
                    {selected ? 'Change featured image' : 'Select an image'}
                </button>
                {selected && (
                    <button
                        type="button"
                        onClick={() => setSelected(undefined)}
                        className="text-sm text-red-700 dark:text-red-400"
                    >
                        Remove
                    </button>
                )}
                {image && <span className="text-sm">{image.original_name}</span>}
            </div>
            <Modal dialogRef={dialog} title="Select a featured image">
                <input
                    aria-label="Search images"
                    placeholder="Search images"
                    className={`${inputClass} mb-3 w-full`}
                    value={search}
                    onChange={(event) => setSearch(event.target.value)}
                />
                {matches.length === 0 && <p>No images found.</p>}
                <div className="grid max-h-[50vh] grid-cols-2 gap-3 overflow-auto sm:grid-cols-3">
                    {matches.map(({ id, original_name }) => (
                        <button
                            type="button"
                            onClick={() => {
                                setSelected(id);
                                dialog.current?.close();
                            }}
                            key={id}
                            className="grid gap-1 rounded-md border border-slate-200 p-2 text-start text-sm hover:border-indigo-500 dark:border-slate-700"
                        >
                            <img
                                src={`/admin/media/${id}/thumbnail`}
                                alt=""
                                loading="lazy"
                                className="aspect-video w-full rounded object-cover"
                            />
                            <span className="break-all">{original_name}</span>
                        </button>
                    ))}
                </div>
            </Modal>
        </div>
    );
}

function MetadataInput({
    field,
    name,
    value,
    canUpload,
    disabled,
}: {
    field: Field;
    name: string;
    value: unknown;
    canUpload: boolean;
    disabled: boolean;
}) {
    const translated = name !== field.field_key;
    const required = !translated && field.is_required;
    const input = `meta_${name}`;
    const text = displayValue(value);
    if (field.field_type === 'rich_text' && field.options.length === 0) {
        return (
            <RichTextEditor
                label={translated ? field.label_ar || field.label : field.label}
                name={input}
                value={text}
                arabic={translated}
                disabled={disabled}
                required={required}
            />
        );
    }
    if (field.field_type === 'media' && field.options.length === 0) {
        const imageOnly = /(?:^|_)image(?:_|$)/.test(field.field_key);
        const label = `${translated ? field.label_ar || field.label : field.label}${translated ? ' (Arabic)' : ''}`;
        return (
            <MetadataUpload
                key={text}
                label={label}
                name={input}
                initial={typeof value === 'number' ? value : undefined}
                imageOnly={imageOnly}
                required={required}
                canUpload={canUpload}
            />
        );
    }
    return (
        <label className="grid gap-1">
            {translated ? field.label_ar || field.label : field.label}
            {translated ? ' (Arabic)' : ''}
            {field.options.length > 0 || field.field_type === 'boolean' ? (
                <select required={required} name={input} defaultValue={text} className={inputClass}>
                    <option value="">Select a value</option>
                    {(field.field_type === 'boolean' ? [true, false] : field.options).map((option) => (
                        <option key={JSON.stringify(option)} value={displayValue(option)}>
                            {displayValue(option)}
                        </option>
                    ))}
                </select>
            ) : ['array', 'object'].includes(field.field_type) ? (
                <textarea
                    required={required}
                    name={input}
                    defaultValue={text}
                    className={inputClass}
                    dir={translated ? 'rtl' : undefined}
                />
            ) : (
                <input
                    required={required}
                    name={input}
                    defaultValue={text}
                    className={inputClass}
                    dir={translated ? 'rtl' : undefined}
                    type={
                        field.field_type === 'media' || field.field_type === 'number'
                            ? 'number'
                            : field.field_type === 'date' || field.field_type === 'url'
                              ? field.field_type
                              : 'text'
                    }
                    step={field.field_type === 'number' ? 'any' : undefined}
                />
            )}
        </label>
    );
}

function MetadataUpload({
    label,
    name,
    initial,
    imageOnly,
    required,
    canUpload,
}: {
    label: string;
    name: string;
    initial?: number;
    imageOnly: boolean;
    required: boolean;
    canUpload: boolean;
}) {
    const [selected, setSelected] = useState(initial);
    const [filename, setFilename] = useState('');
    return (
        <div className="grid gap-2">
            <input type="hidden" name={name} value={selected ?? ''} />
            {canUpload ? (
                <MediaUpload
                    label={label}
                    imageOnly={imageOnly}
                    required={required && !selected}
                    onUpload={(media) => {
                        setSelected(media.id);
                        setFilename(media.original_name);
                    }}
                />
            ) : (
                <p className="text-sm">{label}</p>
            )}
            {selected &&
                (imageOnly && canUpload ? (
                    <img
                        src={`/admin/media/${selected}/thumbnail`}
                        alt=""
                        className="aspect-video w-32 rounded object-cover"
                    />
                ) : (
                    <span className="text-sm">{filename || 'File attached'}</span>
                ))}
            {selected && canUpload && !required && (
                <button
                    type="button"
                    className="w-fit text-sm text-red-700 dark:text-red-400"
                    onClick={() => {
                        setSelected(undefined);
                        setFilename('');
                    }}
                >
                    Remove file
                </button>
            )}
        </div>
    );
}

type JsonValue = null | boolean | number | string | JsonValue[] | { [key: string]: JsonValue };

function displayValue(value: unknown): string {
    if (value == null) return '';
    return typeof value === 'string' ? value : (JSON.stringify(value) ?? '');
}

function fieldValue(field: Field, entry: unknown): JsonValue {
    if (typeof entry !== 'string' || entry === '') return null;
    if (field.field_type === 'number' || field.field_type === 'media') return Number(entry);
    if (field.field_type === 'boolean') return entry === 'true';
    if (field.field_type === 'array' || field.field_type === 'object') {
        try {
            return JSON.parse(entry) as JsonValue;
        } catch {
            return entry;
        }
    }
    return entry;
}

function localDate(timestamp: string) {
    const date = new Date(timestamp);
    return new Date(date.getTime() - date.getTimezoneOffset() * 60_000).toISOString().slice(0, 16);
}
