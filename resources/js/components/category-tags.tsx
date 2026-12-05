export function CategoryTags({ categories, empty = '—' }: { categories: string[]; empty?: string }) {
    if (categories.length === 0) return <span className="text-muted-foreground">{empty}</span>;

    return (
        <ul aria-label="カテゴリ" className="flex flex-wrap gap-1">
            {categories.map((category) => (
                <li key={category} className="max-w-full rounded-lg bg-secondary px-2 py-0.5 text-xs wrap-anywhere">
                    {category}
                </li>
            ))}
        </ul>
    );
}
