import { Form } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { Fragment, useId, useRef, useState, type ComponentRef, type ReactNode } from 'react';

import { Button } from '@/components/ui/button';

type Props = {
    action: string;
    title: string;
    children: (errors: Partial<Record<string, string>>) => ReactNode;
};

export function RegistrationDialog({ action, title, children }: Props) {
    const titleId = useId();
    const dialog = useRef<HTMLDialogElement>(null);
    const form = useRef<ComponentRef<typeof Form>>(null);
    const [registration, setRegistration] = useState(0);

    return (
        <>
            <Button type="button" size="lg" aria-haspopup="dialog" onClick={() => dialog.current?.showModal()}>
                <Plus aria-hidden />
                {title}
            </Button>
            <dialog
                ref={dialog}
                aria-labelledby={titleId}
                onCancel={(event) => {
                    if (form.current?.processing) event.preventDefault();
                }}
                className="m-auto max-h-[calc(100dvh-2rem)] w-[calc(100%-2rem)] max-w-lg overflow-y-auto rounded-xl border bg-card p-5 text-card-foreground shadow-xl backdrop:bg-black/50 sm:p-6"
            >
                <h2 id={titleId} className="mb-5 text-xl font-semibold">
                    {title}
                </h2>
                <Form
                    ref={form}
                    action={action}
                    method="post"
                    options={{ preserveScroll: true }}
                    resetOnSuccess
                    onSuccess={() => {
                        dialog.current?.close();
                        setRegistration((current) => current + 1);
                    }}
                    className="grid gap-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <Fragment key={registration}>{children(errors)}</Fragment>
                            <div className="flex flex-wrap justify-end gap-2">
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="lg"
                                    disabled={processing}
                                    onClick={() => dialog.current?.close()}
                                >
                                    閉じる
                                </Button>
                                <Button type="submit" size="lg" disabled={processing}>
                                    {processing ? '登録中…' : '登録する'}
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </dialog>
        </>
    );
}
