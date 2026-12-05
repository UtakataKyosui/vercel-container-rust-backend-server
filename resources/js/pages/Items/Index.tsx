import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { ItemFields } from '@/components/item-fields';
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
        <Workspace title="アイテム">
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
            <Form
                action="/items"
                method="post"
                resetOnSuccess
                className="grid gap-4 rounded-xl border bg-card p-4 sm:p-5"
            >
                {({ errors, processing }) => (
                    <>
                        <ItemFields errors={errors} categories={categories} />
                        <Button type="submit" size="lg" disabled={processing} className="justify-self-start">
                            アイテムを登録
                        </Button>
                    </>
                )}
            </Form>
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
            {visible.length === 0 ? (
                <p className="rounded-xl border border-dashed p-6 text-center text-sm text-muted-foreground">
                    {items.length === 0 ? 'アイテムはまだありません。' : '該当するアイテムはありません。'}
                </p>
            ) : (
                <ul aria-label="登録したアイテム" className="divide-y rounded-xl border bg-card">
                    {visible.map((item) => (
                        <li key={item.id} className="flex items-center gap-3 p-4 sm:px-5">
                            <Link href={`/items/${item.id}`} aria-hidden tabIndex={-1} className="shrink-0">
                                {item.image_url ? (
                                    <img
                                        src={item.image_url}
                                        alt=""
                                        loading="lazy"
                                        className="size-14 rounded-lg border object-cover"
                                    />
                                ) : (
                                    <div className="flex size-14 items-center justify-center rounded-lg border bg-muted text-xs text-muted-foreground">
                                        No image
                                    </div>
                                )}
                            </Link>
                            <div className="grid min-w-0 flex-1 gap-1">
                                <div className="flex flex-wrap items-center gap-2">
                                    <Link
                                        href={`/items/${item.id}`}
                                        className="min-w-0 font-medium break-words hover:underline"
                                    >
                                        {item.name}
                                    </Link>
                                    {item.category && (
                                        <span className="rounded-full bg-secondary px-2 py-0.5 text-xs">
                                            {item.category}
                                        </span>
                                    )}
                                </div>
                                {item.description && (
                                    <p className="line-clamp-2 text-sm break-words text-muted-foreground">
                                        {item.description}
                                    </p>
                                )}
                                {item.stock === null ? (
                                    <p className="text-sm text-muted-foreground">在庫管理なし</p>
                                ) : item.stock === 0 ? (
                                    <p className="text-sm font-medium text-destructive">在庫なし</p>
                                ) : (
                                    <p className="text-sm text-muted-foreground">在庫 {item.stock}</p>
                                )}
                            </div>
                            <Link
                                href={`/items/${item.id}/edit`}
                                aria-label={`${item.name}を編集`}
                                className={buttonVariants({ variant: 'ghost' })}
                            >
                                編集
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </Workspace>
    );
}
