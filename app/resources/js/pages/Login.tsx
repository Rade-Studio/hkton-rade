import { Form, Head, Link } from '@inertiajs/react';
import { useState } from 'react';
import BocetoZonas from '../components/login/BocetoZonas';

function ErrorCampo({ id, mensaje }: { id: string; mensaje: string }) {
    return (
        <p className="ing-err" id={id} role="alert">
            <svg viewBox="0 0 24 24" aria-hidden="true">
                <circle cx="12" cy="12" r="9" />
                <path d="M12 8v5M12 16.5v.01" />
            </svg>
            <span>{mensaje}</span>
        </p>
    );
}

/** Ingreso en pantalla dividida (design/login/01-pantalla-dividida.html). */
export default function Login() {
    const [verClave, setVerClave] = useState(false);

    return (
        <>
            <Head title="Ingresar — Territorio Previene" />
            <div className="ing-split">
                <section className="ing-vis" aria-label="Presentación">
                    <BocetoZonas />
                    <div className="ing-vis-cab">
                        <div className="marca">
                            <svg width="28" height="28" viewBox="0 0 24 24" aria-hidden="true">
                                <path className="esc" d="M12 2 4 5v6c0 5 3.4 9.4 8 11 4.6-1.6 8-6 8-11V5z" />
                                <path className="chk" d="M8 12.5l2.6 2.6L16 9.8" strokeWidth="2" fill="none" />
                            </svg>
                            <span>Territorio Previene</span>
                        </div>
                    </div>
                    <div className="ing-vis-txt">
                        <h2>¿Qué zonas atender primero, con qué medida y por qué?</h2>
                        <p>
                            Prioriza la prevención del riesgo por zona en Barranquilla: inundación, deslizamiento e
                            incendio forestal en un mismo modelo.
                        </p>
                        <ul className="ing-ley" aria-label="Convenciones del esquema">
                            <li>
                                <i className="l-a" />
                                Amenaza alta
                            </li>
                            <li>
                                <i className="l-m" />
                                Amenaza media
                            </li>
                            <li>
                                <i className="l-c" />
                                Cauce
                            </li>
                        </ul>
                    </div>
                </section>
                <main className="ing-lado">
                    <div className="ing-lado-in">
                        <Form action="/login" method="post" className="ing-form" aria-labelledby="t-ingreso">
                            {({ errors, processing }) => (
                                <>
                                    <div className="ing-cab">
                                        <h1 id="t-ingreso">Ingresar</h1>
                                        <p>Acceso para los equipos de Planeación y Campo.</p>
                                    </div>
                                    <div className="ing-campo">
                                        <label htmlFor="email">Correo</label>
                                        <input
                                            className="ing-in"
                                            id="email"
                                            type="email"
                                            name="email"
                                            autoComplete="username"
                                            required
                                            aria-invalid={errors.email ? true : undefined}
                                            aria-describedby={errors.email ? 'email-err' : undefined}
                                        />
                                        {errors.email && <ErrorCampo id="email-err" mensaje={errors.email} />}
                                    </div>
                                    <div className="ing-campo">
                                        <label htmlFor="password">Contraseña</label>
                                        <div className="ing-clave">
                                            <input
                                                className="ing-in"
                                                id="password"
                                                type={verClave ? 'text' : 'password'}
                                                name="password"
                                                autoComplete="current-password"
                                                required
                                                aria-invalid={errors.email || errors.password ? true : undefined}
                                                aria-describedby={
                                                    errors.password
                                                        ? 'password-err'
                                                        : errors.email
                                                          ? 'email-err'
                                                          : undefined
                                                }
                                            />
                                            <button
                                                type="button"
                                                className="ing-ver"
                                                aria-pressed={verClave}
                                                aria-controls="password"
                                                onClick={() => setVerClave((v) => !v)}
                                            >
                                                <svg viewBox="0 0 24 24" aria-hidden="true">
                                                    {verClave ? (
                                                        <path d="M3 3l18 18M10.6 5.1A10 10 0 0 1 12 5c6.4 0 10 7 10 7a17 17 0 0 1-3.2 4M6.6 6.6C3.7 8.4 2 12 2 12s3.6 7 10 7a9.6 9.6 0 0 0 5.4-1.6M9.9 9.9a3 3 0 0 0 4.2 4.2" />
                                                    ) : (
                                                        <>
                                                            <path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12z" />
                                                            <circle cx="12" cy="12" r="3" />
                                                        </>
                                                    )}
                                                </svg>
                                                <span>{verClave ? 'Ocultar' : 'Mostrar'}</span>
                                            </button>
                                        </div>
                                        {errors.password && <ErrorCampo id="password-err" mensaje={errors.password} />}
                                    </div>
                                    <button
                                        type="submit"
                                        className="ing-enviar"
                                        disabled={processing}
                                        aria-busy={processing}
                                    >
                                        {processing && <span className="ing-giro" aria-hidden="true" />}
                                        <span>{processing ? 'Ingresando…' : 'Ingresar'}</span>
                                    </button>
                                    <p className="ing-sr" aria-live="polite">
                                        {processing ? 'Verificando tus datos' : ''}
                                    </p>
                                </>
                            )}
                        </Form>
                        <p className="ing-publica">
                            ¿Eres ciudadano? <Link href="/">Consulta pública sin ingresar →</Link>
                        </p>
                    </div>
                    <p className="ing-legal">
                        Esquema ilustrativo, sin datos de hogares · Tratamiento de datos según la Ley 1581 de 2012
                    </p>
                </main>
            </div>
        </>
    );
}
