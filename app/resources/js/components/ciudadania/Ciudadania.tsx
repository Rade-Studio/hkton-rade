import '../../../css/ciudadania.css';

import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import type { Seccion } from '../../lib/panel';
import type { Usuario } from '../../pages/Panel';
import { useEstado } from '../panel/estado';
import { Ciudad } from './Ciudad';
import { PASOS } from './comun';
import { Fin } from './Fin';
import { Pasos, type EstadoPasos } from './Pasos';
import { Reporte } from './Reporte';

export type Pantalla = 'inicio' | 'pasos' | 'fin' | 'reporte' | 'ciudad';

const arriba = () => window.scrollTo({ top: 0 });
const Flecha = () => (
    <svg
        width="18"
        height="18"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="2.2"
        aria-hidden="true"
    >
        <path d="M9 6l6 6-6 6" />
    </svg>
);
export const Volver = ({ txt, onClick }: { txt: string; onClick: () => void }) => (
    <button className="civ-volver" onClick={onClick}>
        <svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2.4"
            aria-hidden="true"
        >
            <path d="M15 6l-6 6 6 6" />
        </svg>
        {txt}
    </button>
);
export { Flecha };

/**
 * Vista ciudadana como Ciudadano.dc.html (S6): inicio, cinco pasos, fin, reporte y la ciudad hoy.
 * Solo datos agregados de `/api/panel?ver=publico`; la ficha de una vivienda sale de `POST /api/vivienda` con la clave (S5).
 */
export default function Ciudadania({ seccion }: { seccion: Seccion }) {
    const { d } = useEstado();
    const { auth } = usePage<{ auth: { usuario: Usuario | null } }>().props;
    const [pant, setPant] = useState<Pantalla>(seccion === 'familia' ? 'pasos' : 'inicio');
    const [desde, setDesde] = useState<Pantalla>('inicio');
    const [ps, setPs] = useState<EstadoPasos>({
        paso: 1,
        visto: 0,
        zona: null,
        barrio: '',
        verViv: seccion === 'familia',
    });
    const [rBarrio, setRBarrio] = useState('');

    const ir = (p: Pantalla) => {
        setDesde((x) => (pant === 'reporte' || pant === 'ciudad' ? x : pant));
        setPant(p);
        arriba();
    };
    const atras = () => {
        setPant(desde || 'inicio');
        arriba();
    };
    const atrasTxt =
        desde === 'fin' ? 'Volver al resumen' : desde === 'pasos' ? `Volver al paso ${ps.paso}` : 'Volver al inicio';
    const irReporte = () => {
        setRBarrio((b) => b || ps.barrio);
        ir('reporte');
    };
    const usuario = auth.usuario;

    return (
        <div className="civ">
            <header className="civ-barra">
                <button className="civ-marca" aria-label="Ir al inicio" onClick={() => ir('inicio')}>
                    <svg width="22" height="22" viewBox="0 0 22 22" aria-hidden="true">
                        <rect x="1" y="1" width="20" height="20" fill="none" stroke="#15191e" strokeWidth="1.5" />
                        <path d="M1 13L13 1M1 21L21 1M9 21L21 9" stroke="#a61b1b" strokeWidth="1.5" />
                    </svg>
                    <span>Territorio Previene</span>
                </button>
                <div className="civ-celda">Ciudadanía</div>
                <a className="civ-l123" href="tel:123">
                    Emergencias <b>123</b>
                </a>
            </header>

            <main className="civ-hoja">
                {pant === 'inicio' && (
                    <section className="civ-pant" aria-labelledby="t-inicio">
                        <h1 id="t-inicio">Tu hogar frente al riesgo</h1>
                        <p className="civ-lead">
                            Averigua si tu barrio está en riesgo de inundación, deslizamiento o incendio forestal, y qué
                            hacer. Son cinco pasos cortos.
                        </p>
                        <ol className="civ-lista5">
                            {PASOS.map((t, i) => (
                                <li key={t}>
                                    <span className="civ-n" aria-hidden="true">
                                        {i + 1}
                                    </span>
                                    {t}
                                </li>
                            ))}
                        </ol>
                        <div className="civ-acciones">
                            <button
                                className="civ-prim"
                                onClick={() => {
                                    setPs((s) => ({ ...s, paso: s.visto >= 5 ? 1 : Math.max(1, s.paso) }));
                                    ir('pasos');
                                }}
                            >
                                {ps.visto > 0 ? 'Seguir donde ibas' : 'Empezar'}
                            </button>
                            <button className="civ-sec" onClick={irReporte}>
                                Reportar un riesgo
                            </button>
                        </div>
                        <p className="civ-otra">
                            ¿Solo quieres saber cómo está la ciudad?{' '}
                            <button className="civ-enlace" onClick={() => ir('ciudad')}>
                                Ver la ciudad hoy
                            </button>
                        </p>
                    </section>
                )}
                {pant === 'pasos' && (
                    <Pasos d={d} s={ps} set={setPs} inicio={() => ir('inicio')} fin={() => ir('fin')} arriba={arriba} />
                )}
                {pant === 'fin' && (
                    <Fin
                        d={d}
                        s={ps}
                        ciudad={() => ir('ciudad')}
                        reporte={irReporte}
                        repasar={() => {
                            setPs((s) => ({ ...s, paso: 1 }));
                            ir('pasos');
                        }}
                    />
                )}
                {pant === 'reporte' && (
                    <Reporte
                        d={d}
                        barrio={rBarrio}
                        setBarrio={setRBarrio}
                        volver={<Volver txt={atrasTxt} onClick={atras} />}
                        inicio={() => ir('inicio')}
                    />
                )}
                {pant === 'ciudad' && (
                    <Ciudad
                        d={d}
                        zona={ps.zona}
                        elegir={(z) => setPs((s) => ({ ...s, zona: z }))}
                        volver={<Volver txt={atrasTxt} onClick={atras} />}
                    />
                )}

                <footer className="civ-pie">
                    <p>
                        Esta página solo muestra datos agregados por zona o barrio (Ley 1581 de 2012). Ningún hogar se
                        puede identificar. Datos sintéticos del reto; plano base © colaboradores de OpenStreetMap.
                    </p>
                    <p style={{ marginTop: 10 }}>
                        {!usuario ? (
                            <>
                                ¿Trabajas en la alcaldía? <Link href="/login">Ingresa como funcionario</Link>.
                            </>
                        ) : usuario.rol === 'publico' ? (
                            <>
                                Sesión de {usuario.email}.{' '}
                                <button className="civ-enlace" onClick={() => router.post('/logout')}>
                                    Salir
                                </button>
                            </>
                        ) : (
                            <>
                                Estás viendo la consulta pública. <Link href="/">Volver a tu panel</Link>.
                            </>
                        )}
                    </p>
                </footer>
            </main>
        </div>
    );
}
