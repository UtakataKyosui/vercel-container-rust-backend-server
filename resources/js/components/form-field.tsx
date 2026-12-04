import type { ComponentProps } from 'react';

type Props = Pick<
    ComponentProps<'input'>,
    'name' | 'type' | 'autoComplete' | 'minLength' | 'maxLength' | 'defaultValue'
> & {
    name: string;
    label: string;
    error?: string;
};

export function FormField({ name, label, error, ...input }: Props) {
    return (
        <div className="grid gap-1.5">
            <label className="text-sm font-medium" htmlFor={name}>
                {label}
            </label>
            <input
                {...input}
                id={name}
                name={name}
                required
                aria-invalid={Boolean(error)}
                aria-describedby={error ? `${name}-error` : undefined}
                className="h-10 w-full rounded-lg border border-input bg-background px-3 text-base outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50 aria-invalid:border-destructive"
            />
            {error && (
                <p id={`${name}-error`} role="alert" className="text-sm text-destructive">
                    {error}
                </p>
            )}
        </div>
    );
}
