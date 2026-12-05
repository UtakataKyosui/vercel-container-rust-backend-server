import { X } from 'lucide-react';
import { useId, useRef, useState, type KeyboardEvent } from 'react';

import { Button } from '@/components/ui/button';

function mergeCategories(selected: string[], input: string) {
    const names = input
        .split(/[,、，]/)
        .map((name) => name.trim())
        .filter(Boolean);
    return [...new Set([...selected, ...names])];
}

export function CategoryField({
    initial = [],
    options,
    error,
}: {
    initial?: string[];
    options: string[];
    error?: string;
}) {
    const [selected, setSelected] = useState(initial);
    const [draft, setDraft] = useState('');
    const [open, setOpen] = useState(false);
    const [active, setActive] = useState(-1);
    const input = useRef<HTMLInputElement>(null);
    const listId = useId();
    const query = draft.trim().toLowerCase();
    const suggestions = open
        ? options.filter((name) => !selected.includes(name) && name.toLowerCase().includes(query)).slice(0, 6)
        : [];

    function add(value: string) {
        setSelected((current) => mergeCategories(current, value));
        setDraft('');
        setActive(-1);
        input.current?.focus();
    }

    function handleKey(event: KeyboardEvent<HTMLInputElement>) {
        if (event.nativeEvent.isComposing || event.keyCode === 229) return;

        if (event.key === 'Escape' && suggestions.length > 0) {
            event.preventDefault();
            setOpen(false);
            setActive(-1);
        } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            if (!open || suggestions.length > 0) {
                event.preventDefault();
                setOpen(true);
                setActive(
                    event.key === 'ArrowDown'
                        ? Math.min(active + 1, Math.max(0, suggestions.length - 1))
                        : active <= 0
                          ? suggestions.length - 1
                          : active - 1,
                );
            }
        } else if (event.key === 'Enter') {
            event.preventDefault();
            add(suggestions[active] ?? draft);
        }
    }

    return (
        <div className="grid gap-1.5">
            <input type="hidden" name="category" value={mergeCategories(selected, draft).join(',')} />
            <div className="relative flex flex-wrap items-center gap-1.5 rounded-lg border border-input bg-background p-1.5 focus-within:border-ring">
                {selected.map((name) => (
                    <span
                        key={name}
                        className="inline-flex max-w-full items-center gap-1 rounded-md bg-secondary px-2 py-0.5 text-xs"
                    >
                        <span className="wrap-anywhere">{name}</span>
                        <button
                            type="button"
                            className="grid size-6 shrink-0 place-items-center rounded hover:bg-muted-foreground/20"
                            aria-label={`${name}を削除`}
                            onClick={() => {
                                setSelected((current) => current.filter((category) => category !== name));
                                input.current?.focus();
                            }}
                        >
                            <X className="size-3" aria-hidden />
                        </button>
                    </span>
                ))}
                <input
                    ref={input}
                    id="category"
                    type="text"
                    role="combobox"
                    autoComplete="off"
                    aria-autocomplete="list"
                    aria-expanded={suggestions.length > 0}
                    aria-controls={suggestions.length > 0 ? listId : undefined}
                    aria-activedescendant={suggestions[active] ? `${listId}-${active}` : undefined}
                    aria-invalid={Boolean(error)}
                    aria-describedby={error ? 'category-error category-hint' : 'category-hint'}
                    value={draft}
                    onChange={(event) => {
                        setDraft(event.target.value);
                        setOpen(true);
                        setActive(-1);
                    }}
                    onFocus={() => setOpen(true)}
                    onBlur={() => {
                        setOpen(false);
                        setActive(-1);
                    }}
                    onKeyDown={handleKey}
                    className="min-h-7 min-w-20 flex-1 bg-transparent px-1.5 text-base outline-none"
                />
                <Button type="button" size="sm" variant="ghost" disabled={!query} onClick={() => add(draft)}>
                    追加
                </Button>
                {suggestions.length > 0 && (
                    <ul
                        id={listId}
                        role="listbox"
                        aria-label="カテゴリ候補"
                        className="absolute inset-x-0 top-full z-10 mt-1 grid rounded-lg border bg-card p-1 shadow-lg"
                    >
                        {suggestions.map((name, index) => (
                            // Keep focus on the combobox while selecting with a pointer.
                            <li
                                key={name}
                                id={`${listId}-${index}`}
                                role="option"
                                aria-selected={active === index}
                                className="cursor-pointer rounded px-3 py-2 text-sm wrap-anywhere hover:bg-muted aria-selected:bg-muted"
                                onMouseDown={(event) => event.preventDefault()}
                                onClick={() => add(name)}
                            >
                                {name}
                            </li>
                        ))}
                    </ul>
                )}
            </div>
            <p id="category-hint" className="text-xs text-muted-foreground">
                候補を選ぶか、名前を入力して Enter で追加できます。
            </p>
        </div>
    );
}
