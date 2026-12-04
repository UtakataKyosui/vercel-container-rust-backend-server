import { Form, Link } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button, buttonVariants } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';

type Props = {
    task: { id: number; title: string };
};

export default function Edit({ task }: Props) {
    return (
        <Workspace title="タスクを編集">
            <Form action={`/tasks/${task.id}`} method="put" className="grid gap-4 rounded-xl border bg-card p-4 sm:p-5">
                {({ errors, processing }) => (
                    <>
                        <FormField
                            name="title"
                            label="タスク名"
                            maxLength={255}
                            defaultValue={task.title}
                            error={errors.title}
                        />
                        <div className="flex flex-wrap gap-2">
                            <Button type="submit" size="lg" disabled={processing}>
                                保存
                            </Button>
                            <Link href="/tasks" className={buttonVariants({ size: 'lg', variant: 'outline' })}>
                                一覧に戻る
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </Workspace>
    );
}
