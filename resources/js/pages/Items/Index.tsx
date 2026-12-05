import { Form, Link } from '@inertiajs/react';
import { ImageOff } from 'lucide-react';
import { useState } from 'react';

import { ItemFields } from '@/components/item-fields';
import { ListFilters, ListFilterSelect } from '@/components/list-filters';
import { RegistrationDialog } from '@/components/registration-dialog';
import { Button, buttonVariants } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';
import { searchMatcher } from '@/lib/list-search';

type Item = {
    id: number;
    name: string;
    description: string | null;
    category: string | null;
    image_url: string | null;
    stock: number | null;
};

type Props = {
    items: Item[];
    categories: string[];
    driveAvailable: boolean;
    driveConnected: boolean;
};

const ALL = '';

export default function Index({ items, categories, driveAvailable, driveConnected }: Props) {
    const [query, setQuery] = useState('');
    const [stockFilter, setStockFilter] = useState(ALL);
    const [filter, setFilter] = useState(ALL);
    const visible = filter === ALL ? items : items.filter((item) => item.category === filter);

    const matches = searchMatcher(query);
    const results = visible.filter((item) => {
        const stock = item.stock === null ? 'untracked' : item.stock === 0 ? 'out-of-stock' : 'in-stock';
        return (stockFilter === ALL || stock === stockFilter) && matches(item.name, item.description);
    });

    return (
        <Workspace
            title="アイテム"
            wide
            action={
                <RegistrationDialog action="/items" title="アイテムを登録">
                    {(errors) => <ItemFields errors={errors} categories={categories} />}
                </RegistrationDialog>
            }
        >
            {driveAvailable && (
                <section aria-label="Google Drive" className="grid gap-3 rounded-xl border bg-card p-4 sm:p-5">
                    <p className="text-sm">
                        {driveConnected
                            ? 'Google Drive に連携済みです。アイテムの変更は自動で同期されます。'
                            : 'Google Drive と連携すると、マイドライブの専用フォルダにアイテムと画像を保存します。'}
                    </p>
                    <div className="flex flex-wrap items-center gap-2">
                        {driveConnected && (
                            <Form action="/items/google-drive" method="put">
                                {({ processing }) => (
                                    <Button type="submit" variant="outline" disabled={processing}>
                                        {processing ? '同期中…' : 'すべて同期'}
                                    </Button>
                                )}
                            </Form>
                        )}
                        <Link
                            href="/auth/google-drive/redirect"
                            className={buttonVariants({ variant: driveConnected ? 'ghost' : 'outline' })}
                        >
                            {driveConnected ? 'Google Drive と再連携' : 'Google Drive と連携'}
                        </Link>
                    </div>
                </section>
            )}
            <ListFilters
                label="アイテムを検索"
                placeholder="アイテム名・説明"
                query={query}
                onQueryChange={setQuery}
                count={results.length}
                active={query !== '' || filter !== ALL || stockFilter !== ALL}
                onReset={() => {
                    setQuery('');
                    setFilter(ALL);
                    setStockFilter(ALL);
                }}
            >
                <ListFilterSelect label="カテゴリ" value={filter} onChange={setFilter}>
                    <option value={ALL}>すべてのカテゴリ</option>
                    {categories.map((category) => (
                        <option key={category} value={category}>
                            {category}
                        </option>
                    ))}
                </ListFilterSelect>
                <ListFilterSelect label="在庫" value={stockFilter} onChange={setStockFilter}>
                    <option value={ALL}>すべての在庫状態</option>
                    <option value="in-stock">在庫あり</option>
                    <option value="out-of-stock">在庫切れ</option>
                    <option value="untracked">在庫管理なし</option>
                </ListFilterSelect>
            </ListFilters>
            {results.length === 0 ? (
                <p className="rounded-xl border bg-card px-4 py-8 text-center text-sm text-muted-foreground">
                    {items.length === 0 ? 'アイテムはまだありません。' : '該当するアイテムはありません。'}
                </p>
            ) : (
                <>
                    <ul aria-label="アイテム一覧" className="grid gap-3 md:hidden">
                        {results.map((item) => (
                            <ItemCard key={item.id} item={item} />
                        ))}
                    </ul>
                    <ItemTable items={results} />
                </>
            )}
        </Workspace>
    );
}

function ItemTable({ items }: { items: Item[] }) {
    return (
        <div className="hidden rounded-xl border bg-card md:block">
            <table aria-label="アイテム一覧" className="w-full table-fixed text-sm">
                <thead className="border-b bg-muted/60 text-left text-muted-foreground">
                    <tr>
                        <th scope="col" className="w-20 px-4 py-3 font-medium">
                            画像
                        </th>
                        <th scope="col" className="w-1/4 px-4 py-3 font-medium">
                            アイテム名
                        </th>
                        <th scope="col" className="w-1/5 px-4 py-3 font-medium">
                            カテゴリ
                        </th>
                        <th scope="col" className="px-4 py-3 font-medium">
                            説明
                        </th>
                        <th scope="col" className="w-24 px-4 py-3 text-right font-medium">
                            在庫
                        </th>
                        <th scope="col" className="w-20 px-4 py-3 text-right font-medium">
                            操作
                        </th>
                    </tr>
                </thead>
                <tbody className="divide-y">
                    {items.map((item) => (
                        <ItemRow key={item.id} item={item} />
                    ))}
                </tbody>
            </table>
        </div>
    );
}

function ItemCard({ item }: { item: Item }) {
    return (
        <li className="grid gap-3 rounded-xl border bg-card p-4 text-sm wrap-anywhere">
            <div className="flex items-center gap-3">
                <ItemThumbnail item={item} />
                <Link href={`/items/${item.id}`} className="font-medium underline-offset-4 hover:underline">
                    {item.name}
                </Link>
            </div>
            <dl className="grid gap-2">
                <div>
                    <dt className="text-xs text-muted-foreground">カテゴリ</dt>
                    <dd>{item.category || '—'}</dd>
                </div>
                <div>
                    <dt className="text-xs text-muted-foreground">説明</dt>
                    <dd className="line-clamp-2">{item.description || '—'}</dd>
                </div>
                <div>
                    <dt className="text-xs text-muted-foreground">在庫</dt>
                    <dd className="tabular-nums">
                        <ItemStock stock={item.stock} />
                    </dd>
                </div>
            </dl>
            <div className="justify-self-end">
                <ItemEditLink item={item} />
            </div>
        </li>
    );
}

function ItemRow({ item }: { item: Item }) {
    return (
        <tr className="hover:bg-muted/30 focus-within:bg-muted/30">
            <td className="px-4 py-3">
                <ItemThumbnail item={item} />
            </td>
            <th scope="row" className="px-4 py-3 text-left font-medium wrap-anywhere">
                <Link href={`/items/${item.id}`} className="underline-offset-4 hover:underline">
                    {item.name}
                </Link>
            </th>
            <td className="px-4 py-3 wrap-anywhere">
                {item.category ? (
                    <span className="inline-block rounded-lg bg-secondary px-2 py-0.5 text-xs">{item.category}</span>
                ) : (
                    <span className="text-muted-foreground">—</span>
                )}
            </td>
            <td className="px-4 py-3 text-muted-foreground">
                <p className="line-clamp-2 wrap-anywhere">{item.description || '—'}</p>
            </td>
            <td className="px-3 py-3 text-right wrap-anywhere tabular-nums">
                <ItemStock stock={item.stock} />
            </td>
            <td className="px-3 py-3 text-right">
                <ItemEditLink item={item} />
            </td>
        </tr>
    );
}

function ItemThumbnail({ item }: { item: Item }) {
    return item.image_url ? (
        <Link href={`/items/${item.id}`} aria-hidden tabIndex={-1} className="block shrink-0">
            <img src={item.image_url} alt="" loading="lazy" className="size-11 rounded-lg border object-cover" />
        </Link>
    ) : (
        <div className="flex size-11 shrink-0 items-center justify-center rounded-lg border bg-muted text-muted-foreground">
            <ImageOff className="size-4" aria-hidden />
            <span className="sr-only">画像なし</span>
        </div>
    );
}

function ItemStock({ stock }: { stock: Item['stock'] }) {
    if (stock === null) return <span className="text-xs text-muted-foreground">管理なし</span>;
    if (stock === 0) return <span className="font-medium text-destructive">0</span>;
    return stock;
}

function ItemEditLink({ item }: { item: Item }) {
    return (
        <Link
            href={`/items/${item.id}/edit`}
            aria-label={`${item.name}を編集`}
            className={buttonVariants({ variant: 'ghost' })}
        >
            編集
        </Link>
    );
}
