function normalize(value: string) {
    return value.normalize('NFKC').toLowerCase();
}

export function searchMatcher(query: string) {
    const terms = normalize(query).trim().split(/\s+/).filter(Boolean);
    return (...fields: (string | null)[]) => {
        if (terms.length === 0) return true;

        const searchable = fields.map((field) => normalize(field ?? ''));
        return terms.every((term) => searchable.some((field) => field.includes(term)));
    };
}
