import { Form, Head } from '@inertiajs/react';
import { AdminAccess, buttonClass, inputClass } from '../../components/AdminAccess';
import type { ContentType } from './Posts';

interface ManagedType extends ContentType {
    id: number;
    is_public: boolean;
    status: boolean;
    description?: string;
    icon?: string;
    sort_order: number;
}

export default function PostTypes({
    types,
    permissions,
    status,
}: {
    types: ManagedType[];
    permissions: string[];
    status?: string;
}) {
    return (
        <AdminAccess title="Content types" permissions={permissions} status={status}>
            <Head title="Content types" />
            <details
                open={types.length === 0}
                className="rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900"
            >
                <summary className="cursor-pointer font-semibold">Create content type</summary>
                <TypeForm />
            </details>
            {types.map((type) => (
                <details
                    key={type.name}
                    className="rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900"
                >
                    <summary className="cursor-pointer font-medium">
                        {type.label} {!type.status && <span className="text-sm font-normal">(Disabled)</span>}
                    </summary>
                    <TypeForm type={type} />
                </details>
            ))}
        </AdminAccess>
    );
}

function TypeForm({ type }: { type?: ManagedType }) {
    const customFields = type?.fields
        .filter(({ field_key }) => !field_key.startsWith('seo_'))
        .map((field) => ({
            field_key: field.field_key,
            label: field.label,
            label_ar: field.label_ar,
            field_type: field.field_type,
            is_required: field.is_required,
            is_translatable: field.is_translatable,
            options: field.options,
            default_value: field.default_value,
            validation_rules: field.validation_rules,
        }));
    return (
        <Form
            action={type ? `/admin/post-types/${type.id}` : '/admin/post-types'}
            method={type ? 'put' : 'post'}
            transform={(data) => ({
                ...data,
                is_hierarchical: data.is_hierarchical === 'true',
                is_public: data.is_public === 'true',
                show_in_menu: data.show_in_menu === 'true',
                status: data.status === 'true',
                sort_order: Number(data.sort_order || 0),
            })}
            className="mt-4 grid gap-3"
        >
            {({ errors, processing }) => (
                <>
                    <div className="grid gap-3 md:grid-cols-3">
                        <label className="grid gap-1">
                            Machine name
                            <input
                                required
                                readOnly={!!type}
                                name="name"
                                defaultValue={type?.name}
                                className={inputClass}
                                pattern="[a-z0-9_]+"
                            />
                        </label>
                        <label className="grid gap-1">
                            Label
                            <input required name="label" defaultValue={type?.label} className={inputClass} />
                        </label>
                        <label className="grid gap-1">
                            Arabic label
                            <input name="label_ar" dir="rtl" defaultValue={type?.label_ar} className={inputClass} />
                        </label>
                    </div>
                    <label className="grid gap-1">
                        Description
                        <textarea name="description" defaultValue={type?.description} className={inputClass} />
                    </label>
                    <div className="grid gap-3 md:grid-cols-2">
                        <label className="grid gap-1">
                            Icon name
                            <input name="icon" defaultValue={type?.icon} className={inputClass} />
                        </label>
                        <label className="grid gap-1">
                            Display order
                            <input
                                name="sort_order"
                                type="number"
                                defaultValue={type?.sort_order ?? 0}
                                className={inputClass}
                            />
                        </label>
                    </div>
                    <label className="flex gap-2">
                        <input
                            type="checkbox"
                            name="is_hierarchical"
                            value="true"
                            defaultChecked={type?.is_hierarchical ?? false}
                        />
                        Allow parent content
                    </label>
                    <label className="flex gap-2">
                        <input type="checkbox" name="is_public" value="true" defaultChecked={type?.is_public ?? true} />
                        Allow public access
                    </label>
                    <label className="flex gap-2">
                        <input
                            type="checkbox"
                            name="show_in_menu"
                            value="true"
                            defaultChecked={type?.show_in_menu ?? true}
                        />
                        Show in navigation
                    </label>
                    <label className="flex gap-2">
                        <input type="checkbox" name="status" value="true" defaultChecked={type?.status ?? true} />
                        Enabled
                    </label>
                    <label className="grid gap-1">
                        Field definitions (JSON)
                        <textarea
                            spellCheck={false}
                            name="fields"
                            rows={5}
                            className={`${inputClass} font-mono text-sm`}
                            defaultValue={customFields && JSON.stringify(customFields, null, 2)}
                            placeholder={'[{"field_key":"subtitle","label":"Subtitle","field_type":"string"}]'}
                        />
                    </label>
                    {Object.values(errors).map((error, index) => (
                        <p role="alert" key={index}>
                            {error}
                        </p>
                    ))}
                    <button disabled={processing} className={`${buttonClass} w-fit`}>
                        {type ? 'Save type' : 'Create type'}
                    </button>
                </>
            )}
        </Form>
    );
}
