import '../../../css/inicio.css';

import { useState } from 'react';

import { FormIngreso } from '../login/FormIngreso';
import { MapaVista } from '../login/MapaVista';
import { Flecha } from './Ciudadania';

interface Props {
    seguir: boolean;
    barrio: () => void;
    vivienda: () => void;
    reportar: () => void;
    ciudad: () => void;
    /** Sin sesión se muestra el ingreso de funcionarios; con sesión, solo el sector de la familia. */
    ingreso: boolean;
}

/** Portada con dos sectores (S2): familia o vecino, y funcionario. En celular, la familia va primero. */
export function Portada({ seguir, barrio, vivienda, reportar, ciudad, ingreso }: Props) {
    const [correo, setCorreo] = useState('');
    const acciones: [string, string, string, () => void][] = [
        [
            'ini-barrio',
            seguir ? 'Seguir con el riesgo de mi barrio' : 'Conocer el riesgo de mi barrio',
            'En cinco pasos cortos: qué amenaza tiene tu zona, cómo está el clima hoy y qué hacer.',
            barrio,
        ],
        [
            'ini-vivienda',
            'Consultar mi vivienda',
            'Si te visitó un funcionario: con tu dirección y la clave de la visita ves la ficha de tu casa.',
            vivienda,
        ],
        [
            'ini-reportar',
            'Avisar un riesgo',
            'Cuéntanos qué viste en tu barrio: una grieta, agua que sube o humo. Lo revisa la alcaldía.',
            reportar,
        ],
    ];

    return (
        <div className={ingreso ? 'ini' : 'ini ini-solo'}>
            <section className="ini-familia" aria-labelledby="t-familia">
                <p className="ini-et">Familia o vecino</p>
                <h1 id="t-familia">¿Vives en una zona de riesgo?</h1>
                <p className="ini-lead">
                    Averigua si tu barrio está en riesgo de inundación, deslizamiento o incendio forestal, y qué hacer.
                </p>
                <ul className="ini-acciones">
                    {acciones.map(([c, t, d, f]) => (
                        <li key={c}>
                            <button className={`ini-accion ${c}`} onClick={f}>
                                <span className="ini-accion-txt">
                                    <span className="ini-accion-t">{t}</span>
                                    <span className="ini-accion-d">{d}</span>
                                </span>
                                <Flecha />
                            </button>
                        </li>
                    ))}
                </ul>
                <p className="civ-otra">
                    ¿Solo quieres saber cómo está la ciudad?{' '}
                    <button className="civ-enlace" onClick={ciudad}>
                        Ver la ciudad hoy
                    </button>
                </p>
                <p className="ini-123">
                    Si hay una emergencia ahora, llama a la <a href="tel:123">línea 123</a>.
                </p>
            </section>

            {ingreso && (
                <section className="ini-funcionario ing" aria-labelledby="t-funcionario">
                    <div className="ini-franja">
                        <MapaVista />
                    </div>
                    <div className="ini-func-cuerpo">
                        <p className="ini-et">Funcionario</p>
                        <h2 id="t-funcionario">¿Trabajas en la alcaldía?</h2>
                        <p className="ini-func-lead">Ingresa con tu cuenta institucional.</p>
                        <FormIngreso correo={correo} setCorreo={setCorreo} />
                        <p className="ini-roles">
                            Cada cuenta ve lo suyo: Planeación, costos y plan por zona; Campo, las visitas.
                        </p>
                    </div>
                </section>
            )}
        </div>
    );
}
