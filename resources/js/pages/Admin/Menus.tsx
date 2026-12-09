import { ConfirmButton } from '../../components/tailadmin/Controls';
import { Form, Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { AdminAccess, buttonClass, inputClass } from '../../components/AdminAccess';

interface Item {
    id: number;
    parent_id: number | null;
    title: string;
    title_ar?: string;
    link_type: string;
    post_id?: number;
    url?: string;
    url_ar?: string;
    target: string;
    icon?: string;
    css_class?: string;
    status: boolean;
    sort_order: number;
}

interface Menu {
    id: number;
    name: string;
    name_ar?: string;
    slug: string;
    location: string;
    status: boolean;
    items: Item[];
}

export default function Menus({
    menus,
    permissions,
    status,
    depth,
}: {
    menus: Menu[];
    permissions: string[];
    status?: string;
    depth: number;
}) {
    return (
        <AdminAccess title="Menus" permissions={permissions} status={status}>
            <Head title="Menus" />
            <details className="rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900">
                <summary>Create menu</summary>
                <MenuForm />
            </details>
            {menus.map((menu) => (
                <MenuPanel key={menu.id} menu={menu} maxDepth={depth} />
            ))}
            {menus.length === 0 && <p>No menus found.</p>}
        </AdminAccess>
    );
}

function MenuForm({ menu }: { menu?: Menu }) {
    return (
        <Form
            action={menu ? `/admin/menus/${menu.id}` : '/admin/menus'}
            method={menu ? 'put' : 'post'}
            className="mt-3 grid gap-2"
            transform={(data) => ({ ...data, status: data.status === 'true' })}
        >
            {({ errors, processing }) => (
                <>
                    <label className="grid gap-1">
                        Name
                        <input required name="name" defaultValue={menu?.name} className={inputClass} />
                    </label>
                    <label className="grid gap-1">
                        Arabic name
                        <input name="name_ar" dir="rtl" defaultValue={menu?.name_ar} className={inputClass} />
                    </label>
                    <label className="grid gap-1">
                        Slug
                        <input required name="slug" defaultValue={menu?.slug} className={inputClass} />
                    </label>
                    <label className="grid gap-1">
                        Location
                        <input
                            required
                            name="location"
                            list="menu-locations"
                            defaultValue={menu?.location}
                            className={inputClass}
                        />
                    </label>
                    <datalist id="menu-locations">
                        <option value="header" />
                        <option value="footer" />
                        <option value="quick-links" />
                    </datalist>
                    <label className="flex gap-2">
                        <input type="checkbox" name="status" value="true" defaultChecked={menu?.status ?? true} />
                        Active
                    </label>
                    {Object.values(errors).map((error, index) => (
                        <p key={index} role="alert">
                            {error}
                        </p>
                    ))}
                    <button disabled={processing} className={`${buttonClass} w-fit`}>
                        Save menu
                    </button>
                </>
            )}
        </Form>
    );
}

function MenuPanel({ menu, maxDepth }: { menu: Menu; maxDepth: number }) {
    const [dragged, setDragged] = useState<Item | null>(null);
    const [message, setMessage] = useState('');
    const [moving, setMoving] = useState(false);
    const path = `/admin/menus/${menu.id}/items`;
    function move(parent: number | null, before?: number) {
        if (!dragged || moving || dragged.id === parent || dragged.id === before) return;
        const siblings = menu.items.filter((item) => item.parent_id === parent && item.id !== dragged.id);
        const position = before === undefined ? siblings.length : siblings.findIndex(({ id }) => id === before);
        if (position < 0) return;
        setMoving(true);
        router.put(
            `${path}/${dragged.id}`,
            { ...dragged, parent_id: parent, position },
            {
                preserveScroll: true,
                onError: (errors) => setMessage(Object.values(errors).join(' ')),
                onSuccess: () => setMessage(''),
                onFinish: () => setMoving(false),
            },
        );
        setDragged(null);
    }

    function dropTarget(parent: number | null, before?: number) {
        return (
            <div
                aria-hidden="true"
                className={dragged ? 'h-4 rounded border border-dashed border-brand-500/60 bg-brand-500/10' : 'h-1'}
                onDragOver={(event) => {
                    if (dragged) event.preventDefault();
                }}
                onDrop={(event) => {
                    event.preventDefault();
                    move(parent, before);
                }}
            />
        );
    }

    function tree(parent: number | null, depth = 0) {
        if (depth >= maxDepth) return null;
        const items = menu.items.filter((item) => item.parent_id === parent);
        if (items.length === 0) return null;
        return (
            <ul className="grid gap-2 ps-4">
                {items.map((item) => (
                    <li key={item.id} className="grid gap-2">
                        {dropTarget(parent, item.id)}
                        <details className="rounded border border-slate-200 p-2 dark:border-slate-700">
                            <summary
                                draggable={!moving}
                                onDragStart={(event) => {
                                    event.dataTransfer.setData('text/plain', String(item.id));
                                    event.dataTransfer.effectAllowed = 'move';
                                    setDragged(item);
                                }}
                                onDragEnd={() => setDragged(null)}
                                onDragOver={(event) => event.preventDefault()}
                                onDrop={(event) => {
                                    event.preventDefault();
                                    move(item.id);
                                }}
                                className="cursor-grab rounded-lg px-2 py-2 font-medium hover:bg-gray-100 dark:hover:bg-gray-800"
                            >
                                {item.title} {!item.status && '(Inactive)'}
                            </summary>
                            <ItemForm path={`${path}/${item.id}`} menu={menu} item={item} />
                            <Form action={`${path}/${item.id}`} method="delete">
                                <ConfirmButton prompt={'Delete this item and its children?'}>Delete item</ConfirmButton>
                            </Form>
                        </details>
                        {tree(item.id, depth + 1)}
                    </li>
                ))}
                <li>{dropTarget(parent)}</li>
            </ul>
        );
    }
    return (
        <section className="grid gap-4 rounded-2xl border border-gray-200 bg-white p-5 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900">
            <h2 className="text-xl font-semibold">
                {menu.name} <span className="text-sm font-normal">{menu.location}</span>
            </h2>
            <details>
                <summary>Edit menu details</summary>
                <MenuForm menu={menu} />
            </details>
            <details>
                <summary>Add menu item</summary>
                <ItemForm path={path} menu={menu} />
            </details>
            {message && <p role="alert">{message}</p>}
            <Form action={`/admin/menus/${menu.id}`} method="delete">
                <ConfirmButton prompt={'Delete this menu and all its items?'}>Delete menu</ConfirmButton>
            </Form>
            {tree(null)}
            {menu.status && (
                <a
                    href={`/api/v1/menus/${encodeURIComponent(menu.location)}`}
                    className="w-fit text-sm text-indigo-700 underline dark:text-indigo-400"
                >
                    Preview published menu data
                </a>
            )}
        </section>
    );
}

function ItemForm({ path, menu, item }: { path: string; menu: Menu; item?: Item }) {
    const [type, setType] = useState(item?.link_type ?? 'custom');
    return (
        <Form
            action={path}
            method={item ? 'put' : 'post'}
            className="mt-3 grid gap-2"
            transform={(data) => ({
                ...data,
                link_type: type,
                post_id: data.post_id ? Number(data.post_id) : null,
                parent_id: data.parent_id ? Number(data.parent_id) : null,
                sort_order: Number(data.sort_order || 0),
                status: data.status === 'true',
            })}
        >
            {({ errors, processing }) => (
                <>
                    <label className="grid gap-1">
                        Title
                        <input required name="title" defaultValue={item?.title} className={inputClass} />
                    </label>
                    <label className="grid gap-1">
                        Arabic title
                        <input name="title_ar" dir="rtl" defaultValue={item?.title_ar} className={inputClass} />
                    </label>
                    <label className="grid gap-1">
                        Link type
                        <select value={type} onChange={(event) => setType(event.target.value)} className={inputClass}>
                            <option value="custom">Custom link</option>
                            <option value="post">Internal content</option>
                            <option value="external">External URL</option>
                        </select>
                    </label>
                    {type === 'post' ? (
                        <label className="grid gap-1">
                            Content ID
                            <input
                                required
                                name="post_id"
                                type="number"
                                min="1"
                                defaultValue={item?.post_id}
                                className={inputClass}
                            />
                        </label>
                    ) : (
                        <>
                            <label className="grid gap-1">
                                URL
                                <input required name="url" defaultValue={item?.url} className={inputClass} />
                            </label>
                            <label className="grid gap-1">
                                Arabic URL
                                <input name="url_ar" defaultValue={item?.url_ar} className={inputClass} />
                            </label>
                        </>
                    )}
                    <label className="grid gap-1">
                        Parent
                        <select name="parent_id" defaultValue={item?.parent_id ?? ''} className={inputClass}>
                            <option value="">No parent</option>
                            {menu.items
                                .filter((value) => value.id !== item?.id)
                                .map((value) => (
                                    <option key={value.id} value={value.id}>
                                        {value.title}
                                    </option>
                                ))}
                        </select>
                    </label>
                    <label className="grid gap-1">
                        Display order
                        <input
                            name="sort_order"
                            type="number"
                            defaultValue={item?.sort_order ?? 0}
                            className={inputClass}
                        />
                    </label>
                    <label className="grid gap-1">
                        Open in
                        <select name="target" defaultValue={item?.target ?? '_self'} className={inputClass}>
                            <option value="_self">Same tab</option>
                            <option value="_blank">New tab</option>
                        </select>
                    </label>
                    <label className="flex gap-2">
                        <input name="status" type="checkbox" value="true" defaultChecked={item?.status ?? true} />
                        Active
                    </label>
                    <div className="grid gap-3 md:grid-cols-2">
                        <label className="grid gap-1">
                            Icon name
                            <input name="icon" defaultValue={item?.icon} className={inputClass} />
                        </label>
                        <label className="grid gap-1">
                            CSS class
                            <input name="css_class" defaultValue={item?.css_class} className={inputClass} />
                        </label>
                    </div>
                    {Object.values(errors).map((error, index) => (
                        <p key={index} role="alert">
                            {error}
                        </p>
                    ))}
                    <button disabled={processing} className={`${buttonClass} w-fit`}>
                        Save item
                    </button>
                </>
            )}
        </Form>
    );
}
