import { Form, Link } from '@inertiajs/react';
import { Check, RotateCcw } from 'lucide-react';
import { useState } from 'react';

import { FormField } from '@/components/form-field';
import { ListFilters, ListFilterSelect } from '@/components/list-filters';
import { RegistrationDialog } from '@/components/registration-dialog';
import { Button, buttonVariants } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';
import { searchMatcher } from '@/lib/list-search';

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
    const [query, setQuery] = useState('');
    const [status, setStatus] = useState('');
    const completed = tasks.filter((task) => task.completed);
    const columns = [
        { status: 'actionable', title: '今できること', indicator: 'bg-sky-500', tasks: actionable },
        { status: 'waiting', title: '待ち', indicator: 'bg-amber-500', tasks: waiting },
        { status: 'completed', title: '完了', indicator: 'bg-emerald-500', tasks: completed },
    ];
    const matches = searchMatcher(query);
    const results = columns
        .filter((column) => !status || column.status === status)
        .map((column) => ({ ...column, tasks: column.tasks.filter((task) => matches(task.title)) }));
    const count = results.reduce((total, column) => total + column.tasks.length, 0);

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
            <ListFilters
                label="タスクを検索"
                placeholder="タスク名"
                query={query}
                onQueryChange={setQuery}
                count={count}
                active={query !== '' || status !== ''}
                onReset={() => {
                    setQuery('');
                    setStatus('');
                }}
            >
                <ListFilterSelect label="状態" value={status} onChange={setStatus}>
                    <option value="">すべての状態</option>
                    {columns.map((column) => (
                        <option key={column.status} value={column.status}>
                            {column.title}
                        </option>
                    ))}
                </ListFilterSelect>
            </ListFilters>
            {results.some((column) => column.status === 'actionable' && column.tasks.length > 0) && (
                <p className="text-sm text-muted-foreground">
                    完了にすると、必要なアイテムの在庫が必要数ぶん減ります。
                </p>
            )}
            {count === 0 && query.trim() !== '' ? (
                <p className="rounded-xl border bg-card px-4 py-8 text-center text-sm text-muted-foreground">
                    該当するタスクはありません。
                </p>
            ) : (
                <div
                    role="region"
                    aria-label="タスクのカンバン"
                    className={`grid grid-cols-1 gap-4 ${status ? '' : 'md:grid-cols-3'}`}
                >
                    {results.map((column) => (
                        <TaskColumn
                            key={column.status}
                            title={column.title}
                            indicator={column.indicator}
                            tasks={column.tasks}
                        />
                    ))}
                </div>
            )}
        </Workspace>
    );
}

function TaskColumn({ title, indicator, tasks }: { title: string; indicator: string; tasks: (Task | WaitingTask)[] }) {
    return (
        <section className="min-w-0 rounded-xl border bg-muted/60 p-3 md:min-h-56">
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
