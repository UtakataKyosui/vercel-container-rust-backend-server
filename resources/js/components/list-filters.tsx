import { Search } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';

const controlClass =
    'h-10 w-full rounded-lg border border-input bg-background px-3 text-base outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50';

export function ListFilters({
    label,
    placeholder,
    query,
    onQueryChange,
    children,
    count,
    active,
    onReset,
}: {
    label: string;
    placeholder: string;
    query: string;
    onQueryChange: (query: string) => void;
    children: ReactNode;
    count: number;
    active: boolean;
    onReset: () => void;
}) {
    return (
        <div role="search" aria-label={label} className="grid gap-3 rounded-xl border bg-card p-4">
            <div className="flex flex-wrap items-end gap-3">
                <label className="grid min-w-44 flex-[2] gap-1 text-sm font-medium">
                    {label}
                    <span className="relative">
                        <Search
                            aria-hidden
                            className="pointer-events-none absolute top-3 left-3 size-4 text-muted-foreground"
                        />
                        <input
                            type="search"
                            value={query}
                            onChange={(event) => onQueryChange(event.target.value)}
                            placeholder={placeholder}
                            className={`${controlClass} pl-9`}
                        />
                    </span>
                </label>
                {children}
                <Button type="button" variant="outline" className="h-10" disabled={!active} onClick={onReset}>
                    条件をクリア
                </Button>
            </div>
            <p role="status" className="text-sm text-muted-foreground tabular-nums">
                {count}件
            </p>
        </div>
    );
}

export function ListFilterSelect({
    label,
    value,
    onChange,
    children,
}: {
    label: string;
    value: string;
    onChange: (value: string) => void;
    children: ReactNode;
}) {
    return (
        <label className="grid w-36 min-w-32 flex-1 gap-1 text-sm font-medium">
            {label}
            <select value={value} onChange={(event) => onChange(event.target.value)} className={controlClass}>
                {children}
            </select>
        </label>
    );
}
