import { Form, Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';

type Props = {
    title: string;
    children: ReactNode;
};

export function Workspace({ title, children }: Props) {
    const { component, props } = usePage<{ status: string | null; driveStatus: string | null }>();

    return (
        <div lang="ja" className="min-h-dvh bg-muted/30">
            <Head title={title} />
            <header className="border-b bg-background">
                <div className="mx-auto flex min-h-16 max-w-3xl items-center justify-between gap-4 px-4 sm:px-6">
                    <nav aria-label="メインメニュー" className="flex items-center gap-4">
                        <Link
                            href="/tasks"
                            aria-current={component === 'Tasks/Index' ? 'page' : undefined}
                            className="text-sm font-medium underline-offset-4 hover:underline aria-[current=page]:underline"
                        >
                            タスク
                        </Link>
                        <Link
                            href="/items"
                            aria-current={component === 'Items/Index' ? 'page' : undefined}
                            className="text-sm font-medium underline-offset-4 hover:underline aria-[current=page]:underline"
                        >
                            アイテム
                        </Link>
                    </nav>
                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <Button type="submit" variant="outline" disabled={processing}>
                                ログアウト
                            </Button>
                        )}
                    </Form>
                </div>
            </header>
            <main className="mx-auto grid max-w-3xl gap-6 px-4 py-8 sm:px-6 sm:py-12">
                <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
                {props.status && (
                    <p role="status" className="rounded-lg border bg-card px-4 py-3 text-sm">
                        {props.status}
                    </p>
                )}
                {props.driveStatus && (
                    <p role="status" className="rounded-lg border bg-card px-4 py-3 text-sm">
                        {props.driveStatus}
                    </p>
                )}
                {children}
            </main>
        </div>
    );
}
