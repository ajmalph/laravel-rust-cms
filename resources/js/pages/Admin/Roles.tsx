import { ConfirmButton } from '../../components/tailadmin/Controls';
import { Form, Head } from '@inertiajs/react';
import { useState } from 'react';
import { AdminAccess, buttonClass, Checklist, inputClass } from '../../components/AdminAccess';
import type { Choice } from '../../components/AdminAccess';

interface Role extends Choice {
    name: string;
    permission_ids: number[];
}

export default function Roles({
    roles,
    choices,
    permissions,
    status,
    can_edit,
}: {
    roles: Role[];
    choices: Choice[];
    permissions: string[];
    status?: string;
    can_edit: boolean;
}) {
    return (
        <AdminAccess title="Roles and permissions" permissions={permissions} status={status}>
            <Head title="Roles and permissions" />
            {can_edit && <RoleForm choices={choices} />}
            {roles.map((role) =>
                role.name === 'super-administrator' || !can_edit ? (
                    <div
                        key={role.id}
                        className="rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900"
                    >
                        {role.label} ·{' '}
                        {role.name === 'super-administrator'
                            ? 'All permissions'
                            : `${role.permission_ids.length} permissions`}
                    </div>
                ) : (
                    <RoleForm key={role.id} role={role} choices={choices} />
                ),
            )}
        </AdminAccess>
    );
}

function RoleForm({ role, choices }: { role?: Role; choices: Choice[] }) {
    const [ids, setIds] = useState(role?.permission_ids ?? []);
    const builtIn =
        role && ['super-administrator', 'administrator', 'content-manager', 'editor', 'viewer'].includes(role.name);
    return (
        <details className="rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900">
            <summary className="cursor-pointer font-medium">{role?.label ?? 'Create role'}</summary>
            <Form
                action={role ? `/admin/roles/${role.id}` : '/admin/roles'}
                method={role ? 'put' : 'post'}
                transform={(data) => ({ ...data, permission_ids: ids })}
                className="mt-4 grid gap-3"
            >
                {({ errors, processing }) => (
                    <>
                        <input
                            required
                            aria-label="Role name"
                            name="label"
                            defaultValue={role?.label}
                            placeholder="Role name"
                            className={inputClass}
                        />
                        <Checklist choices={choices} selected={ids} onChange={setIds} />
                        {Object.values(errors).map((error, index) => (
                            <p role="alert" key={index}>
                                {error}
                            </p>
                        ))}
                        <button disabled={processing} className={`${buttonClass} w-fit`}>
                            {role ? 'Save role' : 'Create role'}
                        </button>
                    </>
                )}
            </Form>
            {role && !builtIn && (
                <Form action={`/admin/roles/${role.id}`} method="delete">
                    {({ processing, errors }) => (
                        <>
                            <ConfirmButton prompt={`Remove the ${role.label} role?`} disabled={processing}>
                                Remove role
                            </ConfirmButton>
                            {errors.label && <p role="alert">{errors.label}</p>}
                        </>
                    )}
                </Form>
            )}
        </details>
    );
}
