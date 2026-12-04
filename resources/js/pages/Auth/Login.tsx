import { Form, Head, Link } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { GoogleLoginLink } from '@/components/google-login-link';
import { Button } from '@/components/ui/button';

export default function Login({ googleLoginEnabled, status }: { googleLoginEnabled: boolean; status: string | null }) {
    return (
        <main className="mx-auto flex min-h-dvh w-full max-w-md flex-col justify-center gap-6 px-6 py-10">
            <Head title="ログイン" />
            <h1 className="text-3xl font-semibold tracking-tight">ログイン</h1>
            {status && (
                <p role="status" className="text-sm text-muted-foreground">
                    {status}
                </p>
            )}
            {googleLoginEnabled && <GoogleLoginLink />}
            <Form action="/login" method="post" resetOnError={['password']} className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        <FormField
                            name="email"
                            label="メールアドレス"
                            type="email"
                            autoComplete="username"
                            maxLength={255}
                            error={errors.email}
                        />
                        <FormField
                            name="password"
                            label="パスワード"
                            type="password"
                            autoComplete="current-password"
                            error={errors.password}
                        />
                        <Button type="submit" size="lg" disabled={processing}>
                            ログイン
                        </Button>
                    </>
                )}
            </Form>
            <Link href="/register" className="text-sm underline underline-offset-4">
                アカウントを作成
            </Link>
        </main>
    );
}
