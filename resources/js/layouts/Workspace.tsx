import { Form, Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';

type Props = {
    title: string;
    action?: ReactNode;
    wide?: boolean;
    children: ReactNode;
};

export function Workspace({ title, action, wide = false, children }: Props) {
    const { component, props } = usePage<{ status: string | null; driveStatus: string | null }>();
    const width = wide ? 'max-w-6xl' : 'max-w-3xl';

    return (
        <div lang="ja" className="min-h-dvh bg-muted/30">
            <Head title={title} />
            <header className="border-b bg-background">
                <div
                    className={`mx-auto flex min-h-16 flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-2 sm:px-6 ${width}`}
                >
                    <nav aria-label="メインメニュー" className="flex flex-wrap items-center gap-4">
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
                        <Link
                            href="/mcp-tokens"
                            aria-current={component === 'McpTokens/Index' ? 'page' : undefined}
                            className="text-sm font-medium underline-offset-4 hover:underline aria-[current=page]:underline"
                        >
                            MCP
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
            <main className={`mx-auto grid grid-cols-1 gap-6 px-4 py-8 sm:px-6 sm:py-12 ${width}`}>
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <h1 className="min-w-0 text-2xl font-semibold tracking-tight wrap-anywhere sm:text-3xl">{title}</h1>
                    {action}
                </div>
                {props.status && (
                    <p role="status" className="rounded-lg border bg-card px-4 py-3 text-sm wrap-anywhere">
                        {props.status}
                    </p>
                )}
                {props.driveStatus && (
                    <p role="status" className="rounded-lg border bg-card px-4 py-3 text-sm wrap-anywhere">
                        {props.driveStatus}
                    </p>
                )}
                {children}
            </main>
        </div>
    );
}
