import { useEffect, useRef, useState } from 'react';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

interface Props {
    laravelVersion: string;
}

const docs = 'https://laravel.com/rust/docs';

const features = [
    { title: 'Inertia 前端', description: '以 React、TypeScript 與 Tailwind 打造的單頁應用體驗。' },
    { title: 'RESTful API', description: '路由 /api 底下提供數學、羅馬數字、客戶、短網址等範例端點。' },
    { title: '模型與遷移', description: '型別安全的模型、關聯、工廠與資料庫遷移。' },
    { title: '事件與佇列', description: '事件、監聽器與佇列任務，並提供測試用的 fake。' },
];

export default function Welcome({ laravelVersion }: Props) {
    return (
        <>
            <div className="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white text-[#706f6c]">
                <Terrain />

                <main className="relative z-10 flex max-w-2xl flex-col items-center gap-6 px-6 text-center">
                    <p className="text-xs font-medium tracking-widest text-zinc-450 uppercase">Demo Site</p>
                    <h1 className="text-4xl font-semibold tracking-tight text-zinc-900 sm:text-5xl">
                        Laravel for Rust
                    </h1>
                    <p className="text-base leading-relaxed">
                        這是 Laravel for Rust 的 demo site，用來展示如何以 Laravel 熟悉的開發體驗，搭配 Rust
                        的效能與型別安全，建構完整的網站與 API。
                    </p>
                    <ul className="grid w-full gap-3 text-left text-sm sm:grid-cols-2">
                        {features.map((feature) => (
                            <li key={feature.title} className="rounded-lg border border-zinc-200 bg-white/70 p-4">
                                <h2 className="font-medium text-zinc-900">{feature.title}</h2>
                                <p className="mt-1 leading-relaxed">{feature.description}</p>
                            </li>
                        ))}
                    </ul>
                </main>

                <footer className="absolute inset-x-0 bottom-6 flex items-center justify-center gap-4">
                    <img
                        src={laravel}
                        alt="Laravel"
                        title={`Laravel for Rust v${laravelVersion}`}
                        className="h-6 w-auto opacity-65"
                    />
                    <a
                        href={docs}
                        target="_blank"
                        className="font-medium text-zinc-450 underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500 text-[11px]"
                    >
                        Documentation
                    </a>
                </footer>
            </div>
        </>
    );
}

/** Draws the WebGPU terrain, keeping the sky image for browsers without WebGPU. */
function Terrain() {
    const canvas = useRef<HTMLCanvasElement>(null);
    const [rendering, setRendering] = useState(false);

    useEffect(() => {
        let stop: (() => void) | undefined;
        let cancelled = false;

        import('../welcome/terrain')
            .then(({ renderTerrain }) => renderTerrain(canvas.current!))
            .then((dispose) => {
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
                <div
                    className="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
                    style={{ backgroundImage: `url(${sky})` }}
                />
            )}
            <canvas ref={canvas} aria-hidden className="pointer-events-none absolute inset-0 size-full" />
        </>
    );
}
