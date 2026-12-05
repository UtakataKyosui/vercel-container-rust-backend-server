import { Form, Link } from '@inertiajs/react';

import { ItemFields, type ItemValues } from '@/components/item-fields';
import { Button, buttonVariants } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';

type Props = {
    item: ItemValues & { id: number; name: string };
    categories?: string[];
};

export default function Edit({ item, categories }: Props) {
    return (
        <Workspace title="アイテムを編集">
            <Form action={`/items/${item.id}`} method="put" className="grid gap-4 rounded-xl border bg-card p-4 sm:p-5">
                {({ errors, processing }) => (
                    <>
                        <ItemFields errors={errors} categories={categories} item={item} />
                        <div className="flex flex-wrap gap-2">
                            <Button type="submit" size="lg" disabled={processing}>
                                保存
                            </Button>
                            <Link href="/items" className={buttonVariants({ size: 'lg', variant: 'outline' })}>
                                一覧に戻る
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </Workspace>
    );
}
