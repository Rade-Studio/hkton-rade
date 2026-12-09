import { Form, Head } from '@inertiajs/react';

/** Ingreso: tarjeta pequeña con los tokens del diseño (el lienzo no tiene pantalla de ingreso). */
export default function Login() {
    return (
        <>
            <Head title="Ingresar — Territorio Previene" />
            <main className="grid min-h-screen place-items-center p-6">
                <Form action="/login" method="post" className="card grid w-full max-w-[360px] gap-3.5 p-6">
                    {({ errors, processing }) => (
                        <>
                            <div className="marca">
                                <svg width="26" height="26" viewBox="0 0 24 24" aria-hidden="true">
                                    <path className="esc" d="M12 2 4 5v6c0 5 3.4 9.4 8 11 4.6-1.6 8-6 8-11V5z" />
                                    <path className="chk" d="M8 12.5l2.6 2.6L16 9.8" strokeWidth="2" fill="none" />
                                </svg>
                                <span>Territorio Previene</span>
                            </div>
                            <h1 className="text-base">Ingresar</h1>
                            <label className="grid gap-1 text-[13px] font-semibold">
                                Correo
                                <input
                                    type="email"
                                    name="email"
                                    autoComplete="username"
                                    required
                                    className="min-h-11 rounded-lg border border-borde bg-superficie px-3 font-normal"
                                />
                                {errors.email && <span className="et text-riesgo-critico">{errors.email}</span>}
                            </label>
                            <label className="grid gap-1 text-[13px] font-semibold">
                                Contraseña
                                <input
                                    type="password"
                                    name="password"
                                    autoComplete="current-password"
                                    required
                                    className="min-h-11 rounded-lg border border-borde bg-superficie px-3 font-normal"
                                />
                                {errors.password && <span className="et text-riesgo-critico">{errors.password}</span>}
                            </label>
                            <button type="submit" className="btn prim min-h-11" disabled={processing}>
                                Ingresar
                            </button>
                        </>
                    )}
                </Form>
            </main>
        </>
    );
}
