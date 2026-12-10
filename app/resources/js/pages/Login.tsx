import { Form, Head, Link } from '@inertiajs/react';
import { useState } from 'react';

import { MapaVista } from '../components/login/MapaVista';
import { Logo } from '../components/plancha/Logo';

/** Cuentas de prueba: solo en desarrollo y solo llenan el correo, nunca la contraseña (S5). */
const CUENTAS: [string, string][] = import.meta.env.DEV
    ? [
          ['planeacion@previene.test', 'Planeación'],
          ['campo@previene.test', 'Campo'],
          ['publico@previene.test', 'Ciudadanía'],
      ]
    : [];

/** Ingreso como Login.dc.html: plano a la izquierda y formulario de 460 px a la derecha. */
export default function Login() {
    const [correo, setCorreo] = useState('');

    return (
        <>
            <Head title="Ingresar — Aguatek" />
            <div className="ing">
                <div className="ing-plano">
                    <MapaVista />
                    <div className="ing-rotulo">
                        <div>
                            <span className="pl-et">Plancha</span>
                            <span className="ing-rotulo-nom">Barranquilla · Atlántico</span>
                        </div>
                        <div className="ing-rotulo-fuente">
                            <span>Base: OpenStreetMap</span>
                            <span>Datos sintéticos del reto</span>
                        </div>
                    </div>
                </div>

                <main className="ing-lado">
                    <div className="ing-marca">
                        <h1>
                            <Logo junto alto={48} alt="Aguatek" />
                        </h1>
                    </div>
                    <p className="ing-lema">Qué zonas atender primero, con qué medida y por qué.</p>
                    <Form action="/login" method="post" aria-label="Ingresar">
                        {({ errors, processing }) => (
                            <>
                                <label htmlFor="email">Correo</label>
                                <input
                                    id="email"
                                    className="in"
                                    type="email"
                                    name="email"
                                    autoComplete="username"
                                    required
                                    value={correo}
                                    onChange={(e) => setCorreo(e.target.value)}
                                    aria-invalid={errors.email ? true : undefined}
                                    aria-describedby={errors.email ? 'email-err' : undefined}
                                />
                                {errors.email && (
                                    <p className="ing-err" id="email-err" role="alert">
                                        {errors.email}
                                    </p>
                                )}
                                <label htmlFor="password">Contraseña</label>
                                <input
                                    id="password"
                                    className="in"
                                    type="password"
                                    name="password"
                                    autoComplete="current-password"
                                    required
                                    aria-invalid={errors.email || errors.password ? true : undefined}
                                    aria-describedby={errors.password ? 'password-err' : undefined}
                                />
                                {errors.password && (
                                    <p className="ing-err" id="password-err" role="alert">
                                        {errors.password}
                                    </p>
                                )}
                                <button type="submit" className="entrar" disabled={processing} aria-busy={processing}>
                                    {processing ? 'Entrando…' : 'Entrar'}
                                </button>
                            </>
                        )}
                    </Form>
                    {CUENTAS.length > 0 && (
                        <>
                            <p className="ing-cuentas">Cuentas de prueba</p>
                            {CUENTAS.map(([c, r]) => (
                                <button key={c} type="button" className="cuenta" onClick={() => setCorreo(c)}>
                                    <span>{c}</span>
                                    <span className="ing-rol">{r}</span>
                                </button>
                            ))}
                        </>
                    )}
                    <p className="ing-publica">
                        <Link href="/">Consulta pública sin ingresar →</Link>
                    </p>
                    <p className="ing-nota">
                        La cuenta define la vista: planeación ve costos y plan; campo, visitas; la ciudadanía, solo
                        datos por zona.
                    </p>
                </main>
            </div>
        </>
    );
}
