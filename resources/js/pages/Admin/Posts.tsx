import Pagination from '../../components/tailadmin/Pagination';
import { ConfirmButton } from '../../components/tailadmin/Controls';
import { Table } from '../../components/tailadmin/Controls';
import { Form, Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import { AdminAccess, buttonClass, inputClass } from '../../components/AdminAccess';

export const statuses = ['draft', 'pending_review', 'published', 'scheduled', 'archived'];

export interface Field {
    field_key: string;
    label: string;
    label_ar?: string;
    field_type: string;
    is_required: boolean;
    is_translatable: boolean;
    default_value?: unknown;
    options: unknown[];
    validation_rules?: Record<string, number | null>;
}

export interface ContentType {
    name: string;
    label: string;
    label_ar?: string;
    is_hierarchical: boolean;
    show_in_menu: boolean;
    fields: Field[];
}

interface Props {
    posts: { id: number; title: string; post_type: string; status: string; updated_at: string }[];
    types: ContentType[];
    permissions: string[];
    kind: string;
    status_filter: string;
    search: string;
    sort: string;
    page: number;
    next: boolean;
    term?: number;
    filter_terms: { id: number; name: string; taxonomy: string }[];
    status?: string;
}

export default function Posts({
    posts,
    types,
    permissions,
    kind,
    status_filter,
    search,
    sort,
    page,
    next,
    status,
    term,
    filter_terms,
}: Props) {
    const [selected, setSelected] = useState<number[]>([]);
    const [dragged, setDragged] = useState<number | null>(null);
    const [message, setMessage] = useState('');
    const reorderable =
        sort === 'manual' && !status_filter && !search && !term && !!kind && permissions.includes('posts.update');
    function reorder(target: number) {
        if (dragged === null || dragged === target) return;
        const ids = posts.map(({ id }) => id);
        ids.splice(ids.indexOf(dragged), 1);
        ids.splice(ids.indexOf(target), 0, dragged);
        router.post(
            '/admin/posts/reorder',
            { ids },
            {
                preserveScroll: true,
                onError: (errors) => setMessage(Object.values(errors).join(' ')),
                onSuccess: () => setMessage(''),
            },
        );
        setDragged(null);
    }
    const url = (number: number) =>
        `/admin/posts?${new URLSearchParams({ kind, status: status_filter, search, sort, term: term ? String(term) : '', page: String(number) })}`;
    return (
        <AdminAccess title="Content" permissions={permissions} status={status}>
            <Head title="Content" />
            <nav
                aria-label="Content types"
                className="flex flex-wrap gap-3 text-sm text-indigo-700 dark:text-indigo-400"
            >
                {types
                    .filter((type) => type.show_in_menu)
                    .map((type) => (
                        <Link key={type.name} href={`/admin/posts?kind=${type.name}`}>
                            {type.label}
                        </Link>
                    ))}
            </nav>
            <Form action="/admin/posts" method="get" className="flex flex-wrap gap-2">
                <input
                    name="search"
                    aria-label="Search content"
                    placeholder="Search content"
                    defaultValue={search}
                    className={inputClass}
                />
                <select name="kind" aria-label="Content type" defaultValue={kind} className={inputClass}>
                    <option value="">All types</option>
                    {types.map((type) => (
                        <option key={type.name} value={type.name}>
                            {type.label}
                        </option>
                    ))}
                </select>
                <select name="status" aria-label="Status" defaultValue={status_filter} className={inputClass}>
                    <option value="">All statuses</option>
                    {[...statuses, 'trash'].map((value) => (
                        <option key={value} value={value}>
                            {value.replaceAll('_', ' ')}
                        </option>
                    ))}
                </select>
                <select name="term" aria-label="Taxonomy term" defaultValue={term ?? ''} className={inputClass}>
                    <option value="">All taxonomy terms</option>
                    {filter_terms.map(({ id, name, taxonomy }) => (
                        <option key={id} value={id}>
                            {taxonomy} · {name}
                        </option>
                    ))}
                </select>
                <select name="sort" aria-label="Sort content" defaultValue={sort} className={inputClass}>
                    <option value="manual">Manual order</option>
                    <option value="updated">Recently updated</option>
                    <option value="title">Title A–Z</option>
                </select>
                <button className={buttonClass}>Apply filters</button>
                {permissions.includes('posts.create') && (
                    <Link href={`/admin/posts/create?kind=${kind}`} className={buttonClass}>
                        Create content
                    </Link>
                )}
            </Form>
            {permissions.includes('posts.delete') && selected.length > 0 && (
                <Form
                    action="/admin/posts/bulk"
                    method="post"
                    transform={() => ({ ids: selected, action: status_filter === 'trash' ? 'restore' : 'delete' })}

                    onSuccess={() => setSelected([])}
                >
                    {({ errors, processing }) => (
                        <>
                            <ConfirmButton prompt={`Update ${selected.length} selected items?`} disabled={processing}>
                                {status_filter === 'trash' ? 'Restore' : 'Move to trash'} ({selected.length})
                            </ConfirmButton>
                            {Object.values(errors).map((error, index) => (
                                <p key={index} role="alert">
                                    {error}
                                </p>
                            ))}
                        </>
                    )}
                </Form>
            )}
            {message && <p role="alert">{message}</p>}
            {posts.length === 0 ? (
                <p>No content found.</p>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            {[
                                ...(permissions.includes('posts.delete') ? ['Select'] : []),
                                'Title',
                                'Type',
                                'Status',
                                'Updated',
                            ].map((label) => (
                                <th key={label} className="px-4 py-3 text-start">
                                    {label}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        {posts.map((post) => (
                            <tr
                                key={post.id}
                                className="border-t border-slate-100 dark:border-slate-800"
                                draggable={reorderable}
                                onDragStart={() => setDragged(post.id)}
                                onDragEnd={() => setDragged(null)}
                                onDragOver={(event) => {
                                    if (reorderable) event.preventDefault();
                                }}
                                onDrop={(event) => {
                                    event.preventDefault();
                                    reorder(post.id);
                                }}
                            >
                                {permissions.includes('posts.delete') && (
                                    <td className="px-4 py-3">
                                        <input
                                            type="checkbox"
                                            aria-label={`Select ${post.title}`}
                                            checked={selected.includes(post.id)}
                                            onChange={(event) =>
                                                setSelected(
                                                    event.target.checked
                                                        ? [...selected, post.id]
                                                        : selected.filter((id) => id !== post.id),
                                                )
                                            }
                                        />
                                    </td>
                                )}
                                <td className="px-4 py-3">
                                    <Link
                                        href={`/admin/posts/${post.id}`}
                                        className="font-medium text-indigo-700 hover:underline dark:text-indigo-400"
                                    >
                                        {post.title}
                                    </Link>
                                </td>
                                <td className="px-4 py-3">
                                    {types.find((type) => type.name === post.post_type)?.label ?? post.post_type}
                                </td>
                                <td className="px-4 py-3">{post.status.replaceAll('_', ' ')}</td>
                                <td className="px-4 py-3">{post.updated_at.slice(0, 10)}</td>
                            </tr>
                        ))}
                    </tbody>
                </Table>
            )}
            <Pagination label="Content pages" page={page} next={next} url={url} />
        </AdminAccess>
    );
}
