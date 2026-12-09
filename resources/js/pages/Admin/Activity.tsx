import Pagination from '../../components/tailadmin/Pagination';
import { Table } from '../../components/tailadmin/Controls';
import { Head } from '@inertiajs/react';
import { AdminAccess } from '../../components/AdminAccess';

export default function Activity({
    entries,
    permissions,
    page,
    next,
}: {
    entries: { id: number; module: string; action: string; user?: string; created_at: string }[];
    permissions: string[];
    page: number;
    next: boolean;
}) {
    return (
        <AdminAccess title="Activity log" permissions={permissions}>
            <Head title="Activity log" />
            {entries.length === 0 ? (
                <p>No activity recorded.</p>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            {['Time', 'User', 'Module', 'Action'].map((label) => (
                                <th key={label} className="px-4 py-3 text-start">
                                    {label}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        {entries.map((entry) => (
                            <tr className="border-t border-slate-100 dark:border-slate-800" key={entry.id}>
                                <td className="px-4 py-3">{entry.created_at.slice(0, 19).replace('T', ' ')} UTC</td>
                                <td className="px-4 py-3">{entry.user || 'System'}</td>
                                <td className="px-4 py-3">{entry.module}</td>
                                <td className="px-4 py-3">{entry.action}</td>
                            </tr>
                        ))}
                    </tbody>
                </Table>
            )}
            <Pagination
                label="Activity pages"
                page={page}
                next={next}
                url={(number) => `/admin/activity?page=${number}`}
            />
        </AdminAccess>
    );
}
