import { useState } from 'react';

type Props = {
    name: string;
    label: string;
    defaultValue: string | null;
    error?: string;
};

// datetime-local carries no offset, so submit the moment in UTC and show it in the browser's zone.
export function DateTimeField({ name, label, defaultValue, error }: Props) {
    const [local, setLocal] = useState(toLocalInput(defaultValue));
    const id = `${name}-input`;

    return (
        <div className="grid gap-1.5">
            <label className="text-sm font-medium" htmlFor={id}>
                {label}
            </label>
            <input
                id={id}
                type="datetime-local"
                value={local}
                onChange={(event) => setLocal(event.target.value)}
                aria-invalid={Boolean(error)}
                aria-describedby={error ? `${name}-error` : undefined}
                className="h-10 w-full min-w-0 rounded-lg border border-input bg-background px-3 text-base outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50 aria-invalid:border-destructive"
            />
            <input type="hidden" name={name} value={local ? toUtc(local) : ''} />
            {error && (
                <p id={`${name}-error`} role="alert" className="text-sm text-destructive">
                    {error}
                </p>
            )}
        </div>
    );
}

function toLocalInput(value: string | null): string {
    if (!value) {
        return '';
    }
    const date = new Date(value);
    const pad = (part: number) => String(part).padStart(2, '0');

    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

function toUtc(local: string): string {
    return new Date(local).toISOString().replace(/\.\d{3}Z$/, 'Z');
}
