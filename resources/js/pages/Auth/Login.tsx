import { Head } from '@inertiajs/react';

import { GoogleLoginLink } from '@/components/google-login-link';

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
            {googleLoginEnabled ? (
                <GoogleLoginLink />
            ) : (
                <p className="text-sm text-muted-foreground">
                    Google ログインが設定されていないため、ログインできません。
                </p>
            )}
        </main>
    );
}
