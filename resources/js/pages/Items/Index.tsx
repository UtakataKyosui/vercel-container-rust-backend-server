import { Form, Link } from '@inertiajs/react';
import { ImageOff } from 'lucide-react';
import { useState } from 'react';

import { ItemFields } from '@/components/item-fields';
import { RegistrationDialog } from '@/components/registration-dialog';
import { Button, buttonVariants } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';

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
    const [filter, setFilter] = useState(ALL);
    const visible = filter === ALL ? items : items.filter((item) => item.category === filter);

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
            {categories.length > 0 && (
                <div role="group" aria-label="カテゴリで絞り込み" className="flex flex-wrap gap-2">
                    {[ALL, ...categories].map((category) => (
                        <button
                            key={category}
                            type="button"
                            aria-pressed={filter === category}
                            onClick={() => setFilter(category)}
                            className={`h-9 rounded-full border px-3 text-sm ${
                                filter === category ? 'border-primary bg-primary text-primary-foreground' : 'bg-card'
                            }`}
                        >
                            {category === ALL ? 'すべて' : category}
                        </button>
                    ))}
                </div>
            )}
            <div
                role="region"
                aria-label="アイテム一覧"
                tabIndex={0}
                className="overflow-x-auto rounded-xl border bg-card focus-visible:outline-2 focus-visible:outline-ring"
            >
                <table className="w-full min-w-2xl table-fixed text-sm">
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
                        {visible.length === 0 && (
                            <tr>
                                <td colSpan={6} className="px-4 py-8 text-center text-muted-foreground">
                                    {items.length === 0
                                        ? 'アイテムはまだありません。'
                                        : '該当するアイテムはありません。'}
                                </td>
                            </tr>
                        )}
                        {visible.map((item) => (
                            <ItemRow key={item.id} item={item} />
                        ))}
                    </tbody>
                </table>
            </div>
        </Workspace>
    );
}

function ItemRow({ item }: { item: Item }) {
    return (
        <tr className="hover:bg-muted/30 focus-within:bg-muted/30">
            <td className="px-4 py-3">
                {item.image_url ? (
                    <Link href={`/items/${item.id}`} aria-hidden tabIndex={-1} className="block">
                        <img
                            src={item.image_url}
                            alt=""
                            loading="lazy"
                            className="size-11 rounded-lg border object-cover"
                        />
                    </Link>
                ) : (
                    <div className="flex size-11 items-center justify-center rounded-lg border bg-muted text-muted-foreground">
                        <ImageOff className="size-4" aria-hidden />
                        <span className="sr-only">画像なし</span>
                    </div>
                )}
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
            <td className="px-4 py-3 text-right tabular-nums">
                {item.stock === null ? (
                    <span className="text-xs text-muted-foreground">管理なし</span>
                ) : item.stock === 0 ? (
                    <span className="font-medium text-destructive">0</span>
                ) : (
                    item.stock
                )}
            </td>
            <td className="px-4 py-3 text-right">
                <Link
                    href={`/items/${item.id}/edit`}
                    aria-label={`${item.name}を編集`}
                    className={buttonVariants({ variant: 'ghost' })}
                >
                    編集
                </Link>
            </td>
        </tr>
    );
}
