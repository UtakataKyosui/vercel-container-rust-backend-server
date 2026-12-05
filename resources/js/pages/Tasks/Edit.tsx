import { Form, Link } from '@inertiajs/react';
import { CalendarPlus, Check, RotateCcw, X } from 'lucide-react';

import { DateTimeField } from '@/components/date-time-field';
import { FormField } from '@/components/form-field';
import { Button, buttonVariants } from '@/components/ui/button';
import { Workspace } from '@/layouts/Workspace';

type TaskSummary = { id: number; title: string; completed: boolean };
type ItemSummary = { id: number; name: string; stock: number | null };
type RequiredItem = ItemSummary & { prepared: boolean; quantity: number };

type Task = { id: number; title: string; completed: boolean; starts_at: string | null; ends_at: string | null };

type Props = {
    task: Task;
    prerequisites: TaskSummary[];
    available_prerequisites: TaskSummary[];
    required_items: RequiredItem[];
    available_items: ItemSummary[];
    calendar_connected: boolean;
    calendar_registered: boolean;
};

export default function Edit({
    task,
    prerequisites,
    available_prerequisites,
    required_items,
    available_items,
    calendar_connected,
    calendar_registered,
}: Props) {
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
                        <div className="grid gap-4 sm:grid-cols-2">
                            <DateTimeField
                                name="starts_at"
                                label="開始日時"
                                defaultValue={task.starts_at}
                                error={errors.starts_at}
                            />
                            <DateTimeField
                                name="ends_at"
                                label="終了日時"
                                defaultValue={task.ends_at}
                                error={errors.ends_at}
                            />
                        </div>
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

            <CalendarSection task={task} connected={calendar_connected} registered={calendar_registered} />

            <section aria-labelledby="prerequisites-heading" className="grid gap-3">
                <h2 id="prerequisites-heading" className="text-lg font-semibold">
                    先行タスク
                </h2>
                {prerequisites.length === 0 ? (
                    <p className="rounded-xl border border-dashed p-4 text-center text-sm text-muted-foreground">
                        先行タスクはありません。
                    </p>
                ) : (
                    <ul aria-label="先行タスク" className="divide-y rounded-xl border bg-card">
                        {prerequisites.map((prerequisite) => (
                            <li
                                key={prerequisite.id}
                                className="flex flex-col items-start justify-between gap-3 p-4 sm:flex-row sm:items-center sm:px-5"
                            >
                                <div className="grid min-w-0 gap-1">
                                    <p className="font-medium wrap-anywhere">{prerequisite.title}</p>
                                    <p className="text-xs text-muted-foreground">
                                        {prerequisite.completed ? '完了' : '未完了'}
                                    </p>
                                </div>
                                <RemoveButton
                                    action={`/tasks/${task.id}/prerequisites/${prerequisite.id}`}
                                    label={`${prerequisite.title}を先行タスクから外す`}
                                />
                            </li>
                        ))}
                    </ul>
                )}
                {available_prerequisites.length > 0 && (
                    <Form
                        action={`/tasks/${task.id}/prerequisites`}
                        method="post"
                        options={{ preserveScroll: true }}
                        resetOnSuccess
                        className="grid gap-3 rounded-xl border bg-card p-4 sm:p-5"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Select
                                    name="prerequisite_id"
                                    label="先行タスクを追加"
                                    error={errors.prerequisite_id}
                                    options={available_prerequisites.map(({ id, title }) => ({ id, label: title }))}
                                />
                                <Button type="submit" disabled={processing} className="justify-self-start">
                                    追加
                                </Button>
                            </>
                        )}
                    </Form>
                )}
            </section>

            <section aria-labelledby="items-heading" className="grid gap-3">
                <h2 id="items-heading" className="text-lg font-semibold">
                    必要なアイテム
                </h2>
                {required_items.length === 0 ? (
                    <p className="rounded-xl border border-dashed p-4 text-center text-sm text-muted-foreground">
                        必要なアイテムはありません。
                    </p>
                ) : (
                    <ul aria-label="必要なアイテム" className="divide-y rounded-xl border bg-card">
                        {required_items.map((item) => (
                            <li
                                key={item.id}
                                className="flex flex-col items-start justify-between gap-3 p-4 sm:flex-row sm:items-center sm:px-5"
                            >
                                <div className="grid min-w-0 gap-1">
                                    <p className="font-medium wrap-anywhere">{item.name}</p>
                                    <p className="text-xs text-muted-foreground">
                                        {item.prepared ? '準備済み' : '未準備'}・必要数 {item.quantity}・
                                        {item.stock === null ? '在庫管理なし' : '在庫 ' + item.stock}
                                    </p>
                                    {item.stock !== null && item.stock < item.quantity && (
                                        <p role="alert" className="text-xs font-medium text-destructive">
                                            在庫不足（あと {item.quantity - item.stock} 個必要）
                                        </p>
                                    )}
                                </div>
                                <div className="flex max-w-full flex-wrap items-center gap-2 sm:shrink-0">
                                    <Form
                                        action={`/tasks/${task.id}/items/${item.id}/preparation`}
                                        method={item.prepared ? 'delete' : 'put'}
                                        options={{ preserveScroll: true }}
                                    >
                                        {({ processing }) => (
                                            <Button
                                                type="submit"
                                                variant="outline"
                                                disabled={processing}
                                                aria-label={`${item.name}を${item.prepared ? '未準備に戻す' : '準備済みにする'}`}
                                            >
                                                {item.prepared ? <RotateCcw aria-hidden /> : <Check aria-hidden />}
                                                {item.prepared ? '未準備に戻す' : '準備済みにする'}
                                            </Button>
                                        )}
                                    </Form>
                                    {!task.completed && (
                                        <RemoveButton
                                            action={`/tasks/${task.id}/items/${item.id}`}
                                            label={`${item.name}を必要なアイテムから外す`}
                                        />
                                    )}
                                </div>
                            </li>
                        ))}
                    </ul>
                )}
                {!task.completed && available_items.length > 0 && (
                    <Form
                        action={`/tasks/${task.id}/items`}
                        method="post"
                        options={{ preserveScroll: true }}
                        resetOnSuccess
                        className="grid gap-3 rounded-xl border bg-card p-4 sm:p-5"
                    >
                        {({ errors, processing }) => (
                            <>
                                <Select
                                    name="item_id"
                                    label="アイテムを追加"
                                    error={errors.item_id}
                                    options={available_items.map(({ id, name, stock }) => ({
                                        id,
                                        label: stock === null ? name : name + '（在庫 ' + stock + '）',
                                    }))}
                                />
                                <div className="grid gap-1.5">
                                    <label className="text-sm font-medium" htmlFor="quantity">
                                        必要数
                                    </label>
                                    <input
                                        id="quantity"
                                        name="quantity"
                                        type="number"
                                        min={1}
                                        step={1}
                                        defaultValue={1}
                                        required
                                        aria-invalid={Boolean(errors.quantity)}
                                        aria-describedby={errors.quantity ? 'quantity-error' : undefined}
                                        className="h-10 w-full rounded-lg border border-input bg-background px-3 text-base outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50 aria-invalid:border-destructive"
                                    />
                                    {errors.quantity && (
                                        <p id="quantity-error" role="alert" className="text-sm text-destructive">
                                            {errors.quantity}
                                        </p>
                                    )}
                                </div>
                                <Button type="submit" disabled={processing} className="justify-self-start">
                                    追加
                                </Button>
                            </>
                        )}
                    </Form>
                )}
            </section>
        </Workspace>
    );
}

function RemoveButton({ action, label }: { action: string; label: string }) {
    return (
        <Form action={action} method="delete" options={{ preserveScroll: true }}>
            {({ processing }) => (
                <Button type="submit" variant="ghost" disabled={processing} aria-label={label}>
                    <X aria-hidden />
                    外す
                </Button>
            )}
        </Form>
    );
}

function Select({
    name,
    label,
    error,
    options,
}: {
    name: string;
    label: string;
    error?: string;
    options: { id: number; label: string }[];
}) {
    return (
        <div className="grid gap-1.5">
            <label className="text-sm font-medium" htmlFor={name}>
                {label}
            </label>
            <select
                id={name}
                name={name}
                required
                aria-invalid={Boolean(error)}
                aria-describedby={error ? `${name}-error` : undefined}
                className="h-10 w-full min-w-0 rounded-lg border border-input bg-background px-3 text-base outline-none focus-visible:border-ring focus-visible:ring-2 focus-visible:ring-ring/50 aria-invalid:border-destructive"
            >
                {options.map((option) => (
                    <option key={option.id} value={option.id}>
                        {option.label}
                    </option>
                ))}
            </select>
            {error && (
                <p id={`${name}-error`} role="alert" className="text-sm text-destructive">
                    {error}
                </p>
            )}
        </div>
    );
}

function CalendarSection({ task, connected, registered }: { task: Task; connected: boolean; registered: boolean }) {
    return (
        <section aria-labelledby="calendar-heading" className="grid gap-3 rounded-xl border bg-card p-4 sm:p-5">
            <h2 id="calendar-heading" className="text-lg font-semibold">
                Google カレンダー
            </h2>
            <p className="text-sm text-muted-foreground">予定の説明欄に、必要なアイテムと先行タスクを書き出します。</p>
            {!task.starts_at || !task.ends_at ? (
                <p className="text-sm text-muted-foreground">開始日時と終了日時を保存すると登録できます。</p>
            ) : !connected ? (
                <Link
                    href={`/calendar/connection?task=${task.id}`}
                    className={buttonVariants({ variant: 'outline', className: 'justify-self-start' })}
                >
                    Google カレンダーと連携
                </Link>
            ) : (
                <Form action={`/tasks/${task.id}/calendar-event`} method="put" options={{ preserveScroll: true }}>
                    {({ processing }) => (
                        <Button type="submit" disabled={processing}>
                            <CalendarPlus aria-hidden />
                            {registered ? 'カレンダーの予定を更新' : 'カレンダーに登録'}
                        </Button>
                    )}
                </Form>
            )}
        </section>
    );
}
