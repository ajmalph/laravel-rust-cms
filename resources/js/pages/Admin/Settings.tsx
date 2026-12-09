import MediaUpload from '../../components/MediaUpload';
import { Form, Head } from '@inertiajs/react';
import { useState } from 'react';
import { AdminAccess, buttonClass, inputClass } from '../../components/AdminAccess';

const keys = [
    ['website', 'name', 'Website name', '"Example website"'],
    ['website', 'logo', 'Logo', ''],
    ['website', 'favicon', 'Favicon', ''],
    ['website', 'language', 'Default language', '"en"'],
    ['website', 'footer', 'Footer text', '"Copyright"'],
    ['website', 'contact', 'Contact details', '{"email":"info@example.com"}'],
    ['website', 'social', 'Social links', '{"website":"https://example.com"}'],
    ['website', 'seo', 'Default SEO', '{"title":"Example website"}'],
    ['website', 'maintenance', 'Maintenance mode', 'false'],
    ['internal', 'analytics', 'Analytics configuration', '{"enabled":false}'],
];

interface Setting {
    group: string;
    key: string;
    value: unknown;
    is_public: boolean;
}

export default function Settings({
    settings,
    permissions,
    status,
}: {
    settings: Setting[];
    permissions: string[];
    status?: string;
}) {
    const [index, setIndex] = useState(0);
    const [group, key, label, example] = keys[index];
    const current = settings.find((setting) => setting.group === group && setting.key === key);
    return (
        <AdminAccess title="Website settings" permissions={permissions} status={status}>
            <Head title="Website settings" />
            <Form
                action="/admin/settings"
                method="post"
                className="grid max-w-xl gap-3 rounded-2xl border border-gray-200 bg-white p-5 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="group" value={group} />
                        <input type="hidden" name="key" value={key} />
                        <label className="grid gap-1">
                            Setting
                            <select
                                className={inputClass}
                                value={index}
                                onChange={(event) => setIndex(Number(event.target.value))}
                            >
                                {keys.map(([groupName, keyName, label], position) => (
                                    <option key={`${groupName}.${keyName}`} value={position}>
                                        {label}
                                    </option>
                                ))}
                            </select>
                        </label>
                        {['logo', 'favicon'].includes(key) ? (
                            <ImageSetting
                                key={key}
                                label={label}
                                value={typeof current?.value === 'number' ? current.value : undefined}
                                canUpload={permissions.includes('media.manage')}
                            />
                        ) : (
                            <label className="grid gap-1">
                                Value (JSON)
                                <textarea
                                    required
                                    key={index}
                                    rows={6}
                                    name="value"
                                    defaultValue={current && JSON.stringify(current.value, null, 2)}
                                    placeholder={example}
                                    className={inputClass}
                                />
                            </label>
                        )}
                        {Object.values(errors).map((error, position) => (
                            <p role="alert" key={position}>
                                {error}
                            </p>
                        ))}
                        <button disabled={processing} className={`${buttonClass} w-fit`}>
                            Save setting
                        </button>
                    </>
                )}
            </Form>
        </AdminAccess>
    );
}

function ImageSetting({ label, value, canUpload }: { label: string; value?: number; canUpload: boolean }) {
    const [selected, setSelected] = useState(value);
    return (
        <div className="grid gap-2">
            <input type="hidden" name="value" value={selected ?? ''} />
            {canUpload && (
                <MediaUpload
                    label={`Upload ${label.toLowerCase()}`}
                    required={!selected}
                    onUpload={(media) => setSelected(media.id)}
                />
            )}
            {selected && (
                <img
                    src={canUpload ? `/admin/media/${selected}/thumbnail` : `/media/${selected}`}
                    alt={label}
                    className="h-16 max-w-48 object-contain object-start"
                />
            )}
            {!canUpload && <p className="text-sm">Media management permission is required to upload an image.</p>}
        </div>
    );
}
