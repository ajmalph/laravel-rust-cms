import Pagination from '../../components/tailadmin/Pagination';
import { ConfirmButton } from '../../components/tailadmin/Controls';
import { Form, Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { AdminAccess, buttonClass, Checklist, inputClass } from '../../components/AdminAccess';
import type { Choice } from '../../components/AdminAccess';

interface User {
    id: number;
    name: string;
    email: string;
    status: string;
    created_at: string;
    last_login_at: string | null;
    can_edit: boolean;
    role_ids: number[];
    permission_ids: number[];
}

interface Props {
    users: User[];
    roles: Choice[] | null;
    choices: Choice[] | null;
    permissions: string[];
    page: number;
    next: boolean;
    search: string;
    status_filter: string;
    sort: string;
    status?: string;
}

export default function Users(props: Props) {
    const { users, permissions, page, next, search, status_filter, sort } = props;
    const url = (p: number) =>
        `/admin/users?${new URLSearchParams({ search, status: status_filter, sort, page: String(p) })}`;
    return (
        <AdminAccess title="Users" permissions={permissions} status={props.status}>
            <Head title="Users" />
            <Form action="/admin/users" method="get" className="flex flex-wrap gap-2">
                <input
                    aria-label="Search users"
                    name="search"
                    defaultValue={search}
                    placeholder="Search users"
                    className={inputClass}
                />
                <select aria-label="Filter by status" name="status" defaultValue={status_filter} className={inputClass}>
                    <option value="">All statuses</option>
                    <option value="active">Active</option>
                    <option value="inactive">Inactive</option>
                </select>
                <select aria-label="Sort users" name="sort" defaultValue={sort} className={inputClass}>
                    <option value="recent">Newest accounts</option>
                    <option value="name">Name</option>
                    <option value="login">Last login</option>
                </select>
                <button className={buttonClass}>Apply filters</button>
            </Form>
            {permissions.includes('users.create') && (
                <details className="rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900">
                    <summary className="cursor-pointer font-medium">Create user</summary>
                    <Form action="/admin/users" method="post" resetOnSuccess className="mt-4 grid max-w-lg gap-2">
                        {({ errors, processing }) => (
                            <>
                                <input
                                    required
                                    aria-label="Name"
                                    name="name"
                                    placeholder="Name"
                                    className={inputClass}
                                />
                                <input
                                    required
                                    aria-label="Email"
                                    name="email"
                                    type="email"
                                    placeholder="Email"
                                    className={inputClass}
                                />
                                <input
                                    required
                                    aria-label="Password"
                                    name="password"
                                    type="password"
                                    placeholder="Password"
                                    autoComplete="new-password"
                                    className={inputClass}
                                />
                                <input
                                    required
                                    aria-label="Confirm password"
                                    name="password_confirmation"
                                    type="password"
                                    placeholder="Confirm password"
                                    autoComplete="new-password"
                                    className={inputClass}
                                />
                                {Object.values(errors).map((error, index) => (
                                    <p role="alert" key={index}>
                                        {error}
                                    </p>
                                ))}
                                <button disabled={processing} className={buttonClass}>
                                    Create user
                                </button>
                            </>
                        )}
                    </Form>
                </details>
            )}
            {users.length === 0 && (
                <p className="rounded-2xl border border-gray-200 bg-white p-5 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900">
                    No users found.
                </p>
            )}
            {users.map((user) => (
                <UserRow
                    key={user.id}
                    user={user}
                    permissions={permissions}
                    roles={props.roles}
                    choices={props.choices}
                />
            ))}
            <Pagination label="User pages" page={page} next={next} url={url} />
        </AdminAccess>
    );
}

function UserRow({
    user,
    permissions,
    roles,
    choices,
}: {
    user: User;
    permissions: string[];
    roles: Choice[] | null;
    choices: Choice[] | null;
}) {
    const [roleIds, setRoleIds] = useState(user.role_ids);
    const [permissionIds, setPermissionIds] = useState(user.permission_ids);
    const path = `/admin/users/${user.id}`;
    return (
        <details className="rounded-2xl border border-gray-200 bg-white p-4 shadow-theme-xs dark:border-gray-800 dark:bg-gray-900">
            <summary className="cursor-pointer">
                <strong>{user.name}</strong>{' '}
                <span className="ms-2 text-sm text-slate-500">
                    {user.email} · {user.status}
                </span>
            </summary>
            <p className="mt-3 text-sm">
                Created {user.created_at.slice(0, 10)} · Last login {user.last_login_at?.slice(0, 10) ?? 'Never'}
            </p>
            {user.can_edit && permissions.includes('users.update') && (
                <Form
                    action={path}
                    method="put"
                    transform={(data) => ({
                        ...data,
                        ...(roles ? { role_ids: roleIds } : {}),
                        ...(choices ? { permission_ids: permissionIds } : {}),
                    })}
                    className="mt-3 grid gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <input
                                required
                                name="name"
                                aria-label="Name"
                                defaultValue={user.name}
                                className={inputClass}
                            />
                            <select
                                name="status"
                                aria-label="Account status"
                                defaultValue={user.status}
                                className={inputClass}
                            >
                                <option value="active">Active</option>
                                <option value="inactive">Inactive</option>
                            </select>
                            {roles && <Checklist choices={roles} selected={roleIds} onChange={setRoleIds} />}
                            {choices && (
                                <details>
                                    <summary className="cursor-pointer">Direct permissions</summary>
                                    <Checklist choices={choices} selected={permissionIds} onChange={setPermissionIds} />
                                </details>
                            )}
                            {Object.values(errors).map((error, index) => (
                                <p role="alert" key={index}>
                                    {error}
                                </p>
                            ))}
                            <button disabled={processing} className={`${buttonClass} w-fit`}>
                                Save user
                            </button>
                        </>
                    )}
                </Form>
            )}
            {user.can_edit && (
                <div className="mt-3 flex flex-wrap gap-4 text-sm">
                    {permissions.includes('users.update') && (
                        <button
                            type="button"
                            onClick={() => router.post(`${path}/password-reset`, {}, { preserveScroll: true })}
                        >
                            Send reset link
                        </button>
                    )}
                    {permissions.includes('users.delete') && (
                        <Form action={path} method="delete">
                            {({ errors }) => (
                                <>
                                    <ConfirmButton prompt={`Delete ${user.name}?`}>Delete user</ConfirmButton>
                                    {errors.status && <p role="alert">{errors.status}</p>}
                                </>
                            )}
                        </Form>
                    )}
                </div>
            )}
        </details>
    );
}
