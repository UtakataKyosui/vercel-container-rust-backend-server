import { FormField } from '@/components/form-field';

const inputClass =
    'w-full rounded-lg border border-input bg-background px-3 text-base outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50 aria-invalid:border-destructive';

export type ItemValues = {
    name?: string;
    description?: string | null;
    category?: string | null;
    stock?: number | null;
    image_url?: string | null;
};

type Props = {
    errors: Partial<Record<string, string>>;
    categories?: string[];
    item?: ItemValues;
};

function Field({
    name,
    label,
    hint,
    error,
    children,
}: {
    name: string;
    label: string;
    hint?: string;
    error?: string;
    children: React.ReactNode;
}) {
    return (
        <div className="grid gap-1.5">
            <label className="text-sm font-medium" htmlFor={name}>
                {label}
            </label>
            {children}
            {hint && <p className="text-xs text-muted-foreground">{hint}</p>}
            {error && (
                <p id={`${name}-error`} role="alert" className="text-sm text-destructive">
                    {error}
                </p>
            )}
        </div>
    );
}

export function ItemFields({ errors, categories = [], item }: Props) {
    const describedBy = (name: string) => (errors[name] ? `${name}-error` : undefined);

    return (
        <>
            <FormField name="name" label="アイテム名" maxLength={255} defaultValue={item?.name} error={errors.name} />
            <Field name="description" label="説明（任意）" error={errors.description}>
                <textarea
                    id="description"
                    name="description"
                    rows={3}
                    maxLength={2000}
                    defaultValue={item?.description ?? ''}
                    aria-invalid={Boolean(errors.description)}
                    aria-describedby={describedBy('description')}
                    className={`${inputClass} py-2`}
                />
            </Field>
            <div className="grid gap-4 sm:grid-cols-2">
                <Field name="category" label="カテゴリ（任意）" error={errors.category}>
                    <input
                        id="category"
                        name="category"
                        type="text"
                        list="category-options"
                        maxLength={100}
                        defaultValue={item?.category ?? ''}
                        aria-invalid={Boolean(errors.category)}
                        aria-describedby={describedBy('category')}
                        className={`${inputClass} h-10`}
                    />
                    <datalist id="category-options">
                        {categories.map((category) => (
                            <option key={category} value={category} />
                        ))}
                    </datalist>
                </Field>
                <Field name="stock" label="在庫数（任意）" hint="空欄なら在庫を管理しません" error={errors.stock}>
                    <input
                        id="stock"
                        name="stock"
                        type="number"
                        inputMode="numeric"
                        min={0}
                        step={1}
                        defaultValue={item?.stock ?? ''}
                        aria-invalid={Boolean(errors.stock)}
                        aria-describedby={describedBy('stock')}
                        className={`${inputClass} h-10`}
                    />
                    {item && <input type="hidden" name="stock_was" value={item.stock ?? ''} />}
                </Field>
            </div>
            <Field name="image" label="画像（任意）" hint="画像ファイル、2MBまで" error={errors.image}>
                {item?.image_url && (
                    <img src={item.image_url} alt="" className="size-24 rounded-lg border object-cover" />
                )}
                <input
                    id="image"
                    name="image"
                    type="file"
                    accept="image/*"
                    aria-invalid={Boolean(errors.image)}
                    aria-describedby={describedBy('image')}
                    className="block w-full min-w-0 text-sm file:mr-3 file:h-10 file:rounded-lg file:border-0 file:bg-secondary file:px-3 file:text-sm file:font-medium"
                />
            </Field>
            {item?.image_url && (
                <label className="flex items-center gap-2 text-sm">
                    <input type="checkbox" name="remove_image" value="true" className="size-4" />
                    現在の画像を削除する
                </label>
            )}
        </>
    );
}
