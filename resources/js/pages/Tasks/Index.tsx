import { Form, Link } from '@inertiajs/react';
import { Check, RotateCcw } from 'lucide-react';

import { FormField } from '@/components/form-field';
import { RegistrationDialog } from '@/components/registration-dialog';
import { Button, buttonVariants } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';

type Task = {
    id: number;
    title: string;
    completed: boolean;
};

type RequiredItem = { id: number; name: string; prepared: boolean; quantity: number; stock: number | null };

type WaitingTask = Task & {
    waiting_on: { id: number; title: string }[];
    missing_items: RequiredItem[];
    short_items: RequiredItem[];
};

export default function Index({
    tasks,
    actionable,
    waiting,
}: {
    tasks: Task[];
    actionable: Task[];
    waiting: WaitingTask[];
}) {
    const completed = tasks.filter((task) => task.completed);

    return (
        <Workspace
            title="タスク"
            wide
            action={
                <RegistrationDialog action="/tasks" title="タスクを登録">
                    {(errors) => <FormField name="title" label="タスク名" maxLength={255} error={errors.title} />}
                </RegistrationDialog>
            }
        >
            {actionable.length > 0 && (
                <p className="text-sm text-muted-foreground">
                    完了にすると、必要なアイテムの在庫が必要数ぶん減ります。
                </p>
            )}
            <div
                role="region"
                aria-label="タスクのカンバン"
                tabIndex={0}
                className="overflow-x-auto rounded-xl pb-3 focus-visible:outline-2 focus-visible:outline-ring"
            >
                <div className="grid grid-cols-[repeat(3,minmax(15rem,1fr))] gap-4">
                    <TaskColumn title="今できること" indicator="bg-sky-500" tasks={actionable} />
                    <TaskColumn title="待ち" indicator="bg-amber-500" tasks={waiting} />
                    <TaskColumn title="完了" indicator="bg-emerald-500" tasks={completed} />
                </div>
            </div>
        </Workspace>
    );
}

function TaskColumn({ title, indicator, tasks }: { title: string; indicator: string; tasks: (Task | WaitingTask)[] }) {
    return (
        <section className="min-h-56 min-w-0 rounded-xl border bg-muted/60 p-3">
            <header className="mb-3 flex items-center justify-between gap-2 px-1">
                <h2 className="flex items-center gap-2 text-sm font-semibold">
                    <span aria-hidden className={`size-2 rounded-full ${indicator}`} />
                    {title}
                </h2>
                <span className="rounded-full bg-card px-2 py-0.5 text-xs text-muted-foreground tabular-nums">
                    {tasks.length}件
                </span>
            </header>
            {tasks.length === 0 ? (
                <p className="rounded-xl border border-dashed p-4 text-center text-sm text-muted-foreground">
                    タスクはありません。
                </p>
            ) : (
                <ul aria-label={title} className="grid gap-2">
                    {tasks.map((task) => (
                        <TaskCard key={task.id} task={task} />
                    ))}
                </ul>
            )}
        </section>
    );
}

function TaskCard({ task }: { task: Task | WaitingTask }) {
    const waiting = 'waiting_on' in task ? task : null;

    return (
        <li className="grid min-w-0 gap-3 rounded-lg border bg-card p-3 shadow-xs">
            <div className="grid min-w-0 gap-1">
                <h3 className="text-sm font-medium wrap-anywhere">{task.title}</h3>
                {waiting && (
                    <div className="grid gap-0.5 text-xs wrap-anywhere text-muted-foreground">
                        {waiting.waiting_on.length > 0 && (
                            <p>
                                先行タスクが未完了:{' '}
                                {waiting.waiting_on.map((prerequisite) => prerequisite.title).join('、')}
                            </p>
                        )}
                        {waiting.missing_items.length > 0 && (
                            <p>品物が未準備: {waiting.missing_items.map((item) => item.name).join('、')}</p>
                        )}
                        {waiting.short_items.map((item) => (
                            <p key={item.id} className="font-medium text-destructive">
                                在庫不足: {item.name} 必要{item.quantity}/在庫{item.stock ?? 0}
                            </p>
                        ))}
                    </div>
                )}
            </div>
            <div className="flex flex-wrap items-center justify-end gap-2">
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
                            disabled={processing || waiting !== null}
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
