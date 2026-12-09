import { Form, Head } from '@inertiajs/react';
import { useState } from 'react';
import { AdminAccess, buttonClass, inputClass } from '../../components/AdminAccess';
import type { ContentType } from './Posts';

interface Term {
    id: number;
    name: string;
    slug: string;
    name_ar?: string;
    slug_ar?: string;
    parent_id?: number;
}

interface Taxonomy {
    id: number;
    name: string;
    label: string;
    label_ar?: string;
    post_types: string[];
    terms: Term[];
    is_hierarchical: boolean;
}

export default function Taxonomies({
    taxonomies,
    types,
    permissions,
    status,
}: {
    taxonomies: Taxonomy[];
    types: ContentType[];
    permissions: string[];
    status?: string;
}) {
    return (
        <AdminAccess title="Taxonomies" permissions={permissions} status={status}>
            <Head title="Taxonomies" />
            <details className="rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900">
                <summary className="cursor-pointer font-medium">Create taxonomy</summary>
                <TaxonomyForm types={types} />
            </details>
            {taxonomies.map((taxonomy) => (
                <section
                    key={taxonomy.id}
                    className="grid gap-3 rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900"
                >
                    <h2 className="text-xl font-semibold">{taxonomy.label}</h2>
                    <p className="text-sm text-slate-600 dark:text-slate-300">
                        {taxonomy.post_types.join(', ') || 'No content type assigned'}
                    </p>
                    <details>
                        <summary className="cursor-pointer">Edit taxonomy</summary>
                        <TaxonomyForm types={types} taxonomy={taxonomy} />
                    </details>
                    <details>
                        <summary className="cursor-pointer">Add term</summary>
                        <TermForm taxonomy={taxonomy} />
                    </details>
                    {taxonomy.terms.map((term) => (
                        <details className="rounded-md border border-slate-200 p-2 dark:border-slate-800" key={term.id}>
                            <summary className="cursor-pointer text-sm">
                                {term.name} · {term.slug}
                                {term.parent_id
                                    ? ` · Parent: ${taxonomy.terms.find(({ id }) => id === term.parent_id)?.name ?? ''}`
                                    : ''}
                            </summary>
                            <TermForm taxonomy={taxonomy} term={term} />
                        </details>
                    ))}
                </section>
            ))}
        </AdminAccess>
    );
}

function TaxonomyForm({ types, taxonomy }: { types: ContentType[]; taxonomy?: Taxonomy }) {
    const [selected, setSelected] = useState(taxonomy?.post_types ?? []);
    const path = '/admin/taxonomies';
    return (
        <Form
            action={taxonomy ? `${path}/${taxonomy.id}` : path}
            method={taxonomy ? 'put' : 'post'}
            transform={(data) => ({ ...data, post_types: selected, is_hierarchical: data.is_hierarchical === 'true' })}
            className="mt-3 grid max-w-xl gap-2"
        >
            {({ errors, processing }) => (
                <>
                    <label className="grid gap-1">
                        Machine name
                        <input
                            required
                            readOnly={!!taxonomy}
                            name="name"
                            defaultValue={taxonomy?.name}
                            className={inputClass}
                        />
                    </label>
                    <label className="grid gap-1">
                        Label
                        <input required name="label" defaultValue={taxonomy?.label} className={inputClass} />
                    </label>
                    <label className="grid gap-1">
                        Arabic label
                        <input name="label_ar" dir="rtl" defaultValue={taxonomy?.label_ar} className={inputClass} />
                    </label>
                    <label className="flex gap-2">
                        <input
                            name="is_hierarchical"
                            type="checkbox"
                            value="true"
                            defaultChecked={taxonomy?.is_hierarchical}
                        />
                        Allow nested terms
                    </label>
                    <fieldset className="grid gap-1">
                        <legend>Content types</legend>
                        {types.map((type) => (
                            <label key={type.name} className="flex gap-2">
                                <input
                                    type="checkbox"
                                    checked={selected.includes(type.name)}
                                    onChange={(event) =>
                                        setSelected(
                                            event.target.checked
                                                ? [...selected, type.name]
                                                : selected.filter((name) => name !== type.name),
                                        )
                                    }
                                />
                                {type.label}
                            </label>
                        ))}
                    </fieldset>
                    {Object.values(errors).map((error, index) => (
                        <p role="alert" key={index}>
                            {error}
                        </p>
                    ))}
                    <button disabled={processing} className={`${buttonClass} w-fit`}>
                        {taxonomy ? 'Save taxonomy' : 'Create taxonomy'}
                    </button>
                </>
            )}
        </Form>
    );
}

function TermForm({ taxonomy, term }: { taxonomy: Taxonomy; term?: Term }) {
    const path = `/admin/taxonomies/${taxonomy.id}/terms`;
    return (
        <Form
            action={term ? `${path}/${term.id}` : path}
            method={term ? 'put' : 'post'}
            transform={(data) => ({ ...data, parent_id: data.parent_id ? Number(data.parent_id) : null })}
            className="mt-3 grid max-w-xl gap-2"
        >
            {({ errors, processing }) => (
                <>
                    <label className="grid gap-1">
                        Term name
                        <input required name="name" defaultValue={term?.name} className={inputClass} />
                    </label>
                    <label className="grid gap-1">
                        Arabic name
                        <input name="name_ar" dir="rtl" defaultValue={term?.name_ar} className={inputClass} />
                    </label>
                    <label className="grid gap-1">
                        Slug
                        <input required name="slug" defaultValue={term?.slug} className={inputClass} />
                    </label>
                    <label className="grid gap-1">
                        Arabic slug
                        <input name="slug_ar" dir="rtl" defaultValue={term?.slug_ar} className={inputClass} />
                    </label>
                    {taxonomy.is_hierarchical && (
                        <label className="grid gap-1">
                            Parent term
                            <select name="parent_id" defaultValue={term?.parent_id ?? ''} className={inputClass}>
                                <option value="">No parent</option>
                                {taxonomy.terms
                                    .filter(({ id }) => id !== term?.id)
                                    .map(({ id, name }) => (
                                        <option key={id} value={id}>
                                            {name}
                                        </option>
                                    ))}
                            </select>
                        </label>
                    )}
                    {Object.values(errors).map((error, index) => (
                        <p role="alert" key={index}>
                            {error}
                        </p>
                    ))}
                    <button disabled={processing} className={`${buttonClass} w-fit`}>
                        {term ? 'Save term' : 'Add term'}
                    </button>
                </>
            )}
        </Form>
    );
}
