import { Form } from '@inertiajs/react';

import isotipo from '../../../images/jiala-isotipo.svg';

/** Formulario de ingreso compartido por `/login` y la portada: correo, contraseña, «Entrar» y la espera de la diana. */
export function FormIngreso({ correo, setCorreo }: { correo: string; setCorreo: (c: string) => void }) {
    return (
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
                    {processing && <Entrando />}
                </>
            )}
        </Form>
    );
}

/** Mientras se inicia sesión: la diana de la marca con ondas que salen, como una alerta que se anticipa. */
function Entrando() {
    return (
        <div className="ing-cargando" role="status" aria-live="polite">
            <div className="ing-cargando-diana" aria-hidden="true">
                <span className="ing-onda" />
                <span className="ing-onda" />
                <span className="ing-onda" />
                <img src={isotipo} alt="" />
            </div>
            <p className="ing-cargando-lema">Anticipar para proteger</p>
            <p className="ing-cargando-texto">Preparando el mapa de riesgo…</p>
        </div>
    );
}
