import { useEffect, useRef, useState, type ComponentType } from 'react';
import { Head, Link } from '@inertiajs/react';
import { ArrowRight, Check, Clock, GitBranch, Package, ShieldCheck, Zap } from 'lucide-react';

import { buttonVariants } from '@/components/ui/button';

import laravel from '../../images/laravel.svg';

interface Props {
    laravelVersion: string;
}

const docs = 'https://laravel.com/rust/docs';

type Feature = {
    icon: ComponentType<{ className?: string }>;
    title: string;
    body: string;
};

const features: Feature[] = [
    {
        icon: GitBranch,
        title: '前提タスクでつなぐ',
        body: '「これが終わってから」という順番をタスク同士のつながりとして記録します。循環する依存は作れません。',
    },
    {
        icon: Package,
        title: '必要なアイテムを紐づける',
        body: 'タスクに必要な道具や材料をアイテムとして登録し、準備できたかどうかをタスクごとにチェックできます。',
    },
    {
        icon: Zap,
        title: '今できることが一目でわかる',
        body: '前提とアイテムがそろったタスクだけを「着手できる」として表示。待っているタスクには理由を添えます。',
    },
    {
        icon: ShieldCheck,
        title: '順番を飛ばさせない',
        body: '前提タスクが未完了、またはアイテムが未準備のタスクは完了にできません。段取りの抜け漏れを防ぎます。',
    },
];

const steps = [
    { title: 'アイテムを登録する', body: '作業に必要な道具や材料をまとめて登録します。' },
    { title: 'タスクをつなぐ', body: 'タスクを作成し、前提タスクと必要なアイテムを紐づけます。' },
    {
        title: '着手できるものから進める',
        body: 'そろったタスクから順に片づけると、次のタスクが自動で着手可能になります。',
    },
];

const stack = ['Rust', 'Laravel for Rust', 'Inertia + React', 'Tailwind CSS', 'PostgreSQL', 'Vercel Containers'];

export default function Welcome({ laravelVersion }: Props) {
    return (
        <div lang="ja" className="theme-ember min-h-dvh bg-background text-foreground">
            <Head title="ホーム" />
            <SiteHeader />

            <main>
                <section className="relative isolate flex min-h-dvh items-center overflow-hidden pt-16">
                    <Terrain />
                    <div className="pointer-events-none absolute inset-0 -z-10 bg-[linear-gradient(to_bottom,transparent_60%,var(--background))]" />
                    <div className="pointer-events-none absolute inset-0 -z-10 bg-[linear-gradient(to_right,color-mix(in_oklch,var(--background)_85%,transparent)_10%,transparent_70%)]" />
                    <div className="mx-auto w-full max-w-6xl px-6 py-24">
                        <p className="inline-flex items-center gap-2 rounded-full border border-primary/40 bg-primary/10 px-3 py-1 text-xs font-medium text-primary">
                            <span className="size-1.5 rounded-full bg-primary" />
                            Built with Laravel for Rust v{laravelVersion}
                        </p>
                        <h1 className="mt-6 max-w-3xl text-4xl leading-tight font-bold tracking-tight sm:text-6xl sm:leading-tight">
                            次にやることが、
                            <br />
                            <span className="text-primary">迷わずわかる。</span>
                        </h1>
                        <p className="mt-6 max-w-xl text-base leading-relaxed text-muted-foreground sm:text-lg">
                            前提タスクと必要なアイテムをつなげておくだけ。今すぐ着手できるタスクと、ほかのタスクが待っている理由をひと目で把握できます。
                        </p>
                        <div className="mt-10 flex flex-wrap gap-3">
                            <Link
                                href="/workspace"
                                className={buttonVariants({ size: 'lg', className: 'h-11 px-5 text-base' })}
                            >
                                タスクとアイテムを管理
                                <ArrowRight data-icon="inline-end" />
                            </Link>
                            <Link
                                href="/register"
                                className={buttonVariants({
                                    variant: 'secondary',
                                    size: 'lg',
                                    className: 'h-11 border-border px-5 text-base',
                                })}
                            >
                                アカウントを作成
                            </Link>
                        </div>
                    </div>
                </section>

                <section id="features" className="border-t border-border py-24">
                    <div className="mx-auto max-w-6xl px-6">
                        <SectionHeading eyebrow="Features" title="段取りを、仕組みで支える。" />
                        <div className="mt-12 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                            {features.map(({ icon: Icon, title, body }) => (
                                <article
                                    key={title}
                                    className="group rounded-2xl border border-border bg-card p-6 transition hover:border-primary/50"
                                >
                                    <div className="flex size-10 items-center justify-center rounded-lg bg-primary text-primary-foreground">
                                        <Icon className="size-5" />
                                    </div>
                                    <h3 className="mt-5 font-semibold">{title}</h3>
                                    <p className="mt-2 text-sm leading-relaxed text-muted-foreground">{body}</p>
                                </article>
                            ))}
                        </div>
                    </div>
                </section>

                <section id="how" className="border-t border-border py-24">
                    <div className="mx-auto grid max-w-6xl items-center gap-12 px-6 lg:grid-cols-2">
                        <div>
                            <SectionHeading eyebrow="How it works" title="3ステップで、迷いのない作業リストに。" />
                            <ol className="mt-10 grid gap-8">
                                {steps.map(({ title, body }, index) => (
                                    <li key={title} className="flex gap-5">
                                        <span className="font-mono text-2xl font-bold text-primary">
                                            {String(index + 1).padStart(2, '0')}
                                        </span>
                                        <div>
                                            <h3 className="font-semibold">{title}</h3>
                                            <p className="mt-1 text-sm leading-relaxed text-muted-foreground">{body}</p>
                                        </div>
                                    </li>
                                ))}
                            </ol>
                        </div>
                        <TaskPreview />
                    </div>
                </section>

                <section className="border-t border-border py-16">
                    <div className="mx-auto max-w-6xl px-6">
                        <p className="text-center text-xs font-medium tracking-widest text-muted-foreground uppercase">
                            Powered by
                        </p>
                        <ul className="mt-6 flex flex-wrap justify-center gap-3">
                            {stack.map((name) => (
                                <li
                                    key={name}
                                    className="rounded-full border border-border bg-secondary px-4 py-1.5 text-sm text-secondary-foreground"
                                >
                                    {name}
                                </li>
                            ))}
                        </ul>
                    </div>
                </section>

                <section className="px-6 pb-24">
                    <div className="mx-auto flex max-w-6xl flex-col items-start justify-between gap-8 rounded-3xl bg-primary px-8 py-12 text-primary-foreground sm:px-12 md:flex-row md:items-center">
                        <div>
                            <h2 className="text-2xl font-bold tracking-tight sm:text-3xl">
                                さっそく段取りを組んでみる
                            </h2>
                            <p className="mt-2 text-primary-foreground/75">
                                アカウントを作成して、最初のタスクを登録しましょう。
                            </p>
                        </div>
                        <Link
                            href="/workspace"
                            className={buttonVariants({
                                variant: 'secondary',
                                size: 'lg',
                                className: 'h-11 px-5 text-base',
                            })}
                        >
                            はじめる
                            <ArrowRight data-icon="inline-end" />
                        </Link>
                    </div>
                </section>
            </main>

            <footer className="border-t border-border">
                <div className="mx-auto flex max-w-6xl flex-col items-center justify-between gap-4 px-6 py-8 text-sm text-muted-foreground sm:flex-row">
                    <img
                        src={laravel}
                        alt="Laravel"
                        title={`Laravel for Rust v${laravelVersion}`}
                        className="h-6 w-auto opacity-70 invert"
                    />
                    <a
                        href={docs}
                        target="_blank"
                        rel="noreferrer"
                        className="underline decoration-primary/40 underline-offset-4 transition hover:text-primary hover:decoration-primary"
                    >
                        Laravel for Rust Documentation
                    </a>
                </div>
            </footer>
        </div>
    );
}

function SiteHeader() {
    return (
        <header className="fixed inset-x-0 top-0 z-20 border-b border-border bg-background/70 backdrop-blur">
            <div className="mx-auto flex h-16 max-w-6xl items-center justify-between gap-3 px-4 sm:px-6">
                <Link href="/" className="flex shrink-0 items-center gap-2 font-semibold whitespace-nowrap">
                    <span className="flex size-7 items-center justify-center rounded-md bg-primary text-primary-foreground">
                        <Check className="size-4" strokeWidth={3} />
                    </span>
                    <span className="sr-only sm:not-sr-only">Tasks &amp; Items</span>
                </Link>
                <nav aria-label="メインメニュー" className="flex items-center gap-1 sm:gap-2">
                    <a
                        href="#features"
                        className="hidden px-3 text-sm text-muted-foreground transition hover:text-foreground sm:inline"
                    >
                        機能
                    </a>
                    <a
                        href="#how"
                        className="hidden px-3 text-sm text-muted-foreground transition hover:text-foreground sm:inline"
                    >
                        使い方
                    </a>
                    <Link href="/login" className={buttonVariants({ variant: 'ghost' })}>
                        ログイン
                    </Link>
                    <Link href="/register" className={buttonVariants()}>
                        アカウント作成
                    </Link>
                </nav>
            </div>
        </header>
    );
}

function SectionHeading({ eyebrow, title }: { eyebrow: string; title: string }) {
    return (
        <div>
            <p className="font-mono text-xs font-semibold tracking-widest text-primary uppercase">{eyebrow}</p>
            <h2 className="mt-3 text-3xl font-bold tracking-tight sm:text-4xl">{title}</h2>
        </div>
    );
}

/** An illustrative snapshot of the task list, not live data. */
function TaskPreview() {
    return (
        <div aria-hidden className="rounded-2xl border border-border bg-card p-2 shadow-2xl shadow-primary/10">
            <div className="flex items-center gap-1.5 px-3 py-2">
                <span className="size-2.5 rounded-full bg-muted-foreground/30" />
                <span className="size-2.5 rounded-full bg-muted-foreground/30" />
                <span className="size-2.5 rounded-full bg-primary" />
            </div>
            <div className="grid gap-2 rounded-xl bg-background p-4">
                <p className="text-xs font-semibold text-primary">今できること</p>
                <PreviewTask title="材料を買い出しに行く" detail="必要なアイテム: エコバッグ ✓" ready />
                <PreviewTask title="会場を予約する" detail="前提タスクなし" ready />
                <p className="mt-3 text-xs font-semibold text-muted-foreground">待機中</p>
                <PreviewTask title="料理を仕込む" detail="「材料を買い出しに行く」の完了待ち" />
                <PreviewTask title="招待状を送る" detail="アイテム「宛名リスト」が未準備" />
            </div>
        </div>
    );
}

function PreviewTask({ title, detail, ready = false }: { title: string; detail: string; ready?: boolean }) {
    return (
        <div
            className={`flex items-center gap-3 rounded-lg border px-3 py-2.5 ${
                ready ? 'border-primary/40 bg-primary/5' : 'border-border bg-card opacity-70'
            }`}
        >
            {ready ? (
                <Zap className="size-4 shrink-0 text-primary" />
            ) : (
                <Clock className="size-4 shrink-0 text-muted-foreground" />
            )}
            <div className="min-w-0">
                <p className="truncate text-sm font-medium">{title}</p>
                <p className="truncate text-xs text-muted-foreground">{detail}</p>
            </div>
            <span
                className={`ml-auto shrink-0 rounded-full px-2 py-0.5 text-[10px] font-semibold ${
                    ready ? 'bg-primary text-primary-foreground' : 'bg-secondary text-muted-foreground'
                }`}
            >
                {ready ? '着手できる' : '待機中'}
            </span>
        </div>
    );
}

/** Draws the WebGPU terrain, falling back to a static glow for browsers without WebGPU. */
function Terrain() {
    const canvas = useRef<HTMLCanvasElement>(null);
    const [rendering, setRendering] = useState(false);

    useEffect(() => {
        let stop: (() => void) | undefined;
        let cancelled = false;

        import('../welcome/terrain')
            .then(({ renderTerrain }) => {
                if (cancelled || !canvas.current) return;
                return renderTerrain(canvas.current);
            })
            .then((dispose) => {
                if (!dispose) return;
                if (cancelled) return dispose();
                stop = dispose;
                setRendering(true);
            })
            .catch(() => undefined);

        return () => {
            cancelled = true;
            stop?.();
        };
    }, []);

    return (
        <>
            {!rendering && (
                <div className="absolute inset-0 -z-20 bg-[radial-gradient(ellipse_70%_45%_at_50%_75%,color-mix(in_oklch,var(--primary)_35%,transparent),transparent)]" />
            )}
            <canvas ref={canvas} aria-hidden className="pointer-events-none absolute inset-0 -z-20 size-full" />
        </>
    );
}
