export { default as AdminAccess } from '../layouts/AdminLayout';
export { buttonClass, inputClass } from './tailadmin/Controls';

export interface Choice {
    id: number;
    label: string;
    name?: string;
}

export function Checklist({
    choices,
    selected,
    onChange,
}: {
    choices: Choice[];
    selected: number[];
    onChange: (ids: number[]) => void;
}) {
    const groups = Object.groupBy(choices, (choice) => choice.name?.split('.')[0] ?? 'Roles');
    return (
        <div className="grid gap-3">
            {Object.entries(groups).map(([group, entries]) => {
                const items = entries ?? [];
                const selectedAll = items.every(({ id }) => selected.includes(id));
                return (
                    <fieldset
                        key={group}
                        className="grid gap-2 rounded-md border border-slate-200 p-3 dark:border-slate-800"
                    >
                        <legend className="px-1 font-medium capitalize">{group.replaceAll('_', ' ')}</legend>
                        <label className="flex gap-2 text-sm font-medium">
                            <input
                                type="checkbox"
                                checked={selectedAll}
                                onChange={() => {
                                    const ids = items.map(({ id }) => id);
                                    onChange(
                                        selectedAll
                                            ? selected.filter((id) => !ids.includes(id))
                                            : [...new Set([...selected, ...ids])],
                                    );
                                }}
                            />
                            Select all
                        </label>
                        {items.map(({ id, label }) => (
                            <label key={id} className="flex gap-2 text-sm">
                                <input
                                    type="checkbox"
                                    checked={selected.includes(id)}
                                    onChange={(event) =>
                                        onChange(
                                            event.target.checked
                                                ? [...selected, id]
                                                : selected.filter((value) => value !== id),
                                        )
                                    }
                                />
                                {label}
                            </label>
                        ))}
                    </fieldset>
                );
            })}
        </div>
    );
}
