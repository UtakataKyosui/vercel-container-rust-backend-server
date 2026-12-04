import { Form, Link } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button, buttonVariants } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';

type Props = {
    items: { id: number; name: string }[];
};

export default function Index({ items }: Props) {
    return (
        <Workspace title="アイテム">
            <Form
                action="/items"
                method="post"
                resetOnSuccess
                className="grid gap-3 rounded-xl border bg-card p-4 sm:p-5"
            >
                {({ errors, processing }) => (
                    <>
                        <FormField name="name" label="アイテム名" maxLength={255} error={errors.name} />
                        <Button type="submit" size="lg" disabled={processing} className="justify-self-start">
                            アイテムを登録
                        </Button>
                    </>
                )}
            </Form>
            {items.length === 0 ? (
                <p className="rounded-xl border border-dashed p-6 text-center text-sm text-muted-foreground">
                    アイテムはまだありません。
                </p>
            ) : (
                <ul aria-label="登録したアイテム" className="divide-y rounded-xl border bg-card">
                    {items.map((item) => (
                        <li key={item.id} className="flex items-center justify-between gap-3 p-4 sm:px-5">
                            <p className="min-w-0 font-medium break-words">{item.name}</p>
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
