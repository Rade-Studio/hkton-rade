import { Head, Link } from '@inertiajs/react';
import { useState } from 'react';

import { FormIngreso } from '../components/login/FormIngreso';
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
            <Head title="Ingresar — Jiala" />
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
                            <span>Datos sintéticos</span>
                        </div>
                    </div>
                </div>

                <main className="ing-lado">
                    <div className="ing-marca">
                        <h1>
                            <Logo junto alto={48} alt="Jiala" />
                        </h1>
                    </div>
                    <p className="ing-lema">Anticipar para proteger</p>
                    <FormIngreso correo={correo} setCorreo={setCorreo} />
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
