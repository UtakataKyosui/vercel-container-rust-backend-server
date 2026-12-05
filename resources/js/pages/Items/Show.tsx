import { Link } from '@inertiajs/react';

import { CategoryTags } from '@/components/category-tags';
import { buttonVariants } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';

type Props = {
    item: {
        id: number;
        name: string;
        description: string | null;
        categories: string[];
        image_url: string | null;
        stock: number | null;
    };
};

function stockLabel(stock: number | null) {
    if (stock === null) return '在庫管理なし';
    if (stock === 0) return '在庫なし';
    return `${stock}`;
}

export default function Show({ item }: Props) {
    return (
        <Workspace title={item.name}>
            <article className="grid gap-5 rounded-xl border bg-card p-4 sm:p-5 md:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
                {item.image_url ? (
                    <img
                        src={item.image_url}
                        alt={item.name}
                        className="aspect-square w-full rounded-lg border object-cover"
                    />
                ) : (
                    <div className="flex aspect-square w-full items-center justify-center rounded-lg border bg-muted text-sm text-muted-foreground">
                        No image
                    </div>
                )}
                <div className="grid content-start gap-4">
                    <dl className="grid gap-3 text-sm wrap-anywhere">
                        <div className="grid gap-0.5">
                            <dt className="text-muted-foreground">カテゴリ</dt>
                            <dd>
                                <CategoryTags categories={item.categories} empty="未設定" />
                            </dd>
                        </div>
                        <div className="grid gap-0.5">
                            <dt className="text-muted-foreground">在庫</dt>
                            <dd className={item.stock === 0 ? 'font-medium text-destructive' : undefined}>
                                {stockLabel(item.stock)}
                            </dd>
                        </div>
                        <div className="grid gap-0.5">
                            <dt className="text-muted-foreground">説明</dt>
                            <dd className="whitespace-pre-wrap">{item.description ?? '説明はありません。'}</dd>
                        </div>
                    </dl>
                    <div className="flex flex-wrap gap-2">
                        <Link href={`/items/${item.id}/edit`} className={buttonVariants({ size: 'lg' })}>
                            編集
                        </Link>
                        <Link href="/items" className={buttonVariants({ size: 'lg', variant: 'outline' })}>
                            一覧に戻る
                        </Link>
                    </div>
                </div>
            </article>
        </Workspace>
    );
}
