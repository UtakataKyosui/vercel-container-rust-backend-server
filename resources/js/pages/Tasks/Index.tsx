import { Form, Link } from '@inertiajs/react';
import { Check, RotateCcw } from 'lucide-react';

import { FormField } from '@/components/form-field';
import { Button, buttonVariants } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';

type Task = {
    id: number;
    title: string;
    completed: boolean;
};

export default function Index({ tasks }: { tasks: Task[] }) {
    return (
        <Workspace title="タスク">
            <Form
                action="/tasks"
                method="post"
                resetOnSuccess
                className="grid gap-3 rounded-xl border bg-card p-4 sm:p-5"
            >
                {({ errors, processing }) => (
                    <>
                        <FormField name="title" label="タスク名" maxLength={255} error={errors.title} />
                        <Button type="submit" size="lg" disabled={processing} className="justify-self-start">
                            タスクを登録
                        </Button>
                    </>
                )}
            </Form>
            {tasks.length === 0 ? (
                <p className="rounded-xl border border-dashed p-6 text-center text-sm text-muted-foreground">
                    タスクはまだありません。
                </p>
            ) : (
                <ul aria-label="登録したタスク" className="divide-y rounded-xl border bg-card">
                    {tasks.map((task) => (
                        <TaskRow key={task.id} task={task} />
                    ))}
                </ul>
            )}
        </Workspace>
    );
}

function TaskRow({ task }: { task: Task }) {
    return (
        <li className="flex flex-wrap items-center justify-between gap-3 p-4 sm:flex-nowrap sm:px-5">
            <div className="grid min-w-0 gap-1">
                <p className="font-medium break-words">{task.title}</p>
                <p className="text-xs text-muted-foreground">{task.completed ? '完了' : '未完了'}</p>
            </div>
            <div className="flex shrink-0 items-center gap-2">
                <Link
                    href={`/tasks/${task.id}/edit`}
                    aria-label={`${task.title}を編集`}
                    className={buttonVariants({ variant: 'ghost' })}
                >
                    編集
                </Link>
                <Form
                    action={`/tasks/${task.id}/completion`}
                    method={task.completed ? 'delete' : 'put'}
                    options={{ preserveScroll: true }}
                >
                    {({ processing }) => (
                        <Button
                            type="submit"
                            variant="outline"
                            disabled={processing}
                            aria-label={`${task.title}を${task.completed ? '再開' : '完了'}する`}
                        >
                            {task.completed ? <RotateCcw aria-hidden /> : <Check aria-hidden />}
                            {task.completed ? '再開' : '完了にする'}
                        </Button>
                    )}
                </Form>
            </div>
        </li>
    );
}
