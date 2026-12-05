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
                <>
                    <TaskSection
                        title="今できること"
                        emptyText="今すぐ着手できるタスクはありません。"
                        tasks={actionable}
                    />
                    {waiting.length > 0 && <TaskSection title="待ち" tasks={waiting} />}
                    {completed.length > 0 && <TaskSection title="完了" tasks={completed} />}
                </>
            )}
        </Workspace>
    );
}

function TaskSection({
    title,
    emptyText,
    tasks,
}: {
    title: string;
    emptyText?: string;
    tasks: (Task | WaitingTask)[];
}) {
    return (
        <section className="grid gap-2">
            <h2 className="text-sm font-semibold">
                {title}
                <span className="ml-2 font-normal text-muted-foreground">{tasks.length}</span>
            </h2>
            {title === '今できること' && (
                <p className="text-xs text-muted-foreground">
                    完了にすると、必要なアイテムの在庫が必要数ぶん減ります。
                </p>
            )}
            {tasks.length === 0 ? (
                <p className="rounded-xl border border-dashed p-4 text-center text-sm text-muted-foreground">
                    {emptyText}
                </p>
            ) : (
                <ul aria-label={title} className="divide-y rounded-xl border bg-card">
                    {tasks.map((task) => (
                        <TaskRow key={task.id} task={task} />
                    ))}
                </ul>
            )}
        </section>
    );
}

function TaskRow({ task }: { task: Task | WaitingTask }) {
    const waiting = 'waiting_on' in task ? task : null;

    return (
        <li className="flex flex-wrap items-center justify-between gap-3 p-4 sm:flex-nowrap sm:px-5">
            <div className="grid min-w-0 gap-1">
                <p className="font-medium break-words">{task.title}</p>
                {waiting ? (
                    <div className="grid gap-0.5 text-xs text-muted-foreground">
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
                ) : (
                    <p className="text-xs text-muted-foreground">{task.completed ? '完了' : '未完了'}</p>
                )}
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
