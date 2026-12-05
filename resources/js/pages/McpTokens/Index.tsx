import { Form } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';

type Token = {
    id: number;
    name: string;
    last_used_at: string | null;
    created_at: string;
};

type Props = {
    tokens: Token[];
    newToken: string | null;
    mcpUrl: string;
};

const dateTime = new Intl.DateTimeFormat('ja-JP', { dateStyle: 'medium', timeStyle: 'short' });

export default function Index({ tokens, newToken, mcpUrl }: Props) {
    return (
        <Workspace title="MCP トークン">
            <section aria-label="MCP サーバー" className="grid gap-2 rounded-xl border bg-card p-4 text-sm sm:p-5">
                <p>AI クライアントからタスクとアイテムを操作するには、MCP サーバーの URL とトークンを設定します。</p>
                <p>
                    URL: <code className="wrap-anywhere">{mcpUrl}</code>
                </p>
                <p>
                    ヘッダー: <code>Authorization: Bearer &lt;トークン&gt;</code>
                </p>
            </section>
            {newToken && (
                <section
                    aria-label="発行したトークン"
                    className="grid gap-2 rounded-xl border border-primary bg-card p-4 sm:p-5"
                >
                    <p className="text-sm font-medium">トークンを発行しました。この画面を離れると再表示できません。</p>
                    <code className="rounded-lg bg-muted px-3 py-2 text-sm break-all">{newToken}</code>
                </section>
            )}
            <Form
                action="/mcp-tokens"
                method="post"
                resetOnSuccess
                className="grid gap-3 rounded-xl border bg-card p-4 sm:p-5"
            >
                {({ errors, processing }) => (
                    <>
                        <FormField name="name" label="トークン名" maxLength={100} error={errors.name} />
                        <Button type="submit" disabled={processing} className="justify-self-start">
                            トークンを発行
                        </Button>
                    </>
                )}
            </Form>
            {tokens.length === 0 ? (
                <p className="rounded-xl border bg-card px-4 py-8 text-center text-sm text-muted-foreground">
                    トークンはまだありません。
                </p>
            ) : (
                <ul aria-label="トークン一覧" className="grid gap-3">
                    {tokens.map((token) => (
                        <li
                            key={token.id}
                            className="flex flex-wrap items-center justify-between gap-3 rounded-xl border bg-card p-4"
                        >
                            <div className="grid min-w-0 gap-1">
                                <p className="font-medium wrap-anywhere">{token.name}</p>
                                <p className="text-sm text-muted-foreground">
                                    発行: {dateTime.format(new Date(token.created_at))} ・ 最終使用:{' '}
                                    {token.last_used_at ? dateTime.format(new Date(token.last_used_at)) : '未使用'}
                                </p>
                            </div>
                            <Form action={`/mcp-tokens/${token.id}`} method="delete">
                                {({ processing }) => (
                                    <Button type="submit" variant="outline" disabled={processing}>
                                        無効にする
                                    </Button>
                                )}
                            </Form>
                        </li>
                    ))}
                </ul>
            )}
        </Workspace>
    );
}
