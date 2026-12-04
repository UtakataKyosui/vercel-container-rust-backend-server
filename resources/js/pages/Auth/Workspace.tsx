import { Form, Head } from '@inertiajs/react';

import { Button } from '@/components/ui/button';

export default function Workspace() {
    return (
        <main className="mx-auto flex max-w-3xl items-center justify-between gap-4 px-6 py-10">
            <Head title="ワークスペース" />
            <h1 className="text-3xl font-semibold tracking-tight">ワークスペース</h1>
            <Form action="/logout" method="post">
                {({ processing }) => (
                    <Button type="submit" variant="outline" disabled={processing}>
                        ログアウト
                    </Button>
                )}
            </Form>
        </main>
    );
}
