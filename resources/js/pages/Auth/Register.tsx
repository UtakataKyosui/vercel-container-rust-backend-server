import { Form, Head, Link } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { GoogleLoginLink } from '@/components/google-login-link';
import { Button } from '@/components/ui/button';

export default function Register({ googleLoginEnabled }: { googleLoginEnabled: boolean }) {
    return (
        <main className="mx-auto flex min-h-dvh w-full max-w-md flex-col justify-center gap-6 px-6 py-10">
            <Head title="アカウントを作成" />
            <h1 className="text-3xl font-semibold tracking-tight">アカウントを作成</h1>
            {googleLoginEnabled && <GoogleLoginLink />}
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="grid gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <FormField name="name" label="名前" autoComplete="name" maxLength={255} error={errors.name} />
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
                            label="パスワード（12文字以上）"
                            type="password"
                            autoComplete="new-password"
                            minLength={12}
                            error={errors.password}
                        />
                        <FormField
                            name="password_confirmation"
                            label="パスワード（確認）"
                            type="password"
                            autoComplete="new-password"
                            minLength={12}
                            error={errors.password_confirmation}
                        />
                        <Button type="submit" size="lg" disabled={processing}>
                            アカウントを作成
                        </Button>
                    </>
                )}
            </Form>
            <Link href="/login" className="text-sm underline underline-offset-4">
                ログインに戻る
            </Link>
        </main>
    );
}
