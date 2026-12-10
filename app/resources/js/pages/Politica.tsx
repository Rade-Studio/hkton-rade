import { Head, Link } from '@inertiajs/react';

import '../../css/ciudadania.css';

/** «Política de tratamiento de datos» (Ley 1581 de 2012): pública, con la versión que se acepta. */
export default function Politica({ version }: { version: string }) {
    return (
        <>
            <Head title="Política de tratamiento de datos — Territorio Previene" />
            <div className="civ">
                <header className="civ-barra">
                    <Link className="civ-marca" href="/publico" aria-label="Ir a la consulta ciudadana">
                        <svg width="22" height="22" viewBox="0 0 22 22" aria-hidden="true">
                            <rect x="1" y="1" width="20" height="20" fill="none" stroke="#15191e" strokeWidth="1.5" />
                            <path d="M1 13L13 1M1 21L21 1M9 21L21 9" stroke="#a61b1b" strokeWidth="1.5" />
                        </svg>
                        <span>Territorio Previene</span>
                    </Link>
                    <div className="civ-celda">Ciudadanía</div>
                    <a className="civ-l123" href="tel:123">
                        Emergencias <b>123</b>
                    </a>
                </header>
                <main className="civ-hoja">
                    <article className="civ-pant civ-politica" aria-labelledby="t-politica">
                        <h1 id="t-politica">Política de tratamiento de datos</h1>
                        <p className="civ-lead">
                            Cómo usamos los datos que nos das en Mi vivienda, en los avisos por SMS y en los reportes de
                            riesgo (Ley 1581 de 2012).
                        </p>
                        <p className="civ-nota">
                            Versión {version}. Prototipo del reto de prevención del riesgo: los datos de viviendas y
                            hogares son sintéticos.
                        </p>

                        <h2 className="civ-h3">Responsable</h2>
                        <p>
                            Alcaldía de Barranquilla, como entidad que planea la prevención del riesgo (reto con datos
                            sintéticos).
                        </p>

                        <h2 className="civ-h3">Para qué usamos tus datos</h2>
                        <ul className="civ-lista">
                            <li>
                                <b>Mi vivienda:</b> mostrarte el riesgo de tu zona y, con la clave de la visita, el de
                                tu vivienda.
                            </li>
                            <li>
                                <b>Avisos por SMS:</b> escribirte cuando la lluvia en tu zona supera el límite que puede
                                causar una emergencia.
                            </li>
                            <li>
                                <b>Reportes:</b> revisar el riesgo que reportas y, si dejas tu celular, escribirte sobre
                                ese reporte.
                            </li>
                        </ul>

                        <h2 className="civ-h3">Qué datos tratamos</h2>
                        <ul className="civ-lista">
                            <li>Barrio o zona, dirección y clave de la visita (Mi vivienda; no se guardan).</li>
                            <li>Número de celular y zona o barrio (avisos por SMS).</li>
                            <li>Tipo de riesgo, barrio, referencia, descripción y celular opcional (reportes).</li>
                            <li>
                                Qué aceptaste, la versión de esta política y la fecha. No guardamos tu dirección IP:
                                guardamos un código derivado de ella, que no guarda la IP.
                            </li>
                        </ul>
                        <p>
                            Tu celular no se publica. Solo lo ven los funcionarios de Planeación y de Campo, y en sus
                            listas aparece enmascarado. La consulta pública solo muestra datos agregados por zona o
                            barrio.
                        </p>

                        <h2 className="civ-h3">Tus derechos</h2>
                        <ul className="civ-lista">
                            <li>
                                <b>Conocer</b> qué datos tuyos tenemos y para qué los usamos.
                            </li>
                            <li>
                                <b>Actualizar</b> y <b>rectificar</b> los datos que estén incompletos o errados.
                            </li>
                            <li>
                                <b>Suprimir</b> tus datos cuando no sean necesarios para la finalidad.
                            </li>
                            <li>
                                <b>Revocar</b> la autorización: puedes darte de baja de los avisos por SMS en el paso 5
                                de la consulta ciudadana.
                            </li>
                        </ul>

                        <h2 className="civ-h3">Canal de contacto</h2>
                        <p>
                            Para ejercer tus derechos, escribe a la Alcaldía de Barranquilla por sus canales de atención
                            al ciudadano, indicando «Territorio Previene» y tu solicitud. Para una emergencia, llama a
                            la Línea 123.
                        </p>

                        <div className="civ-acciones">
                            <Link className="civ-prim" href="/publico">
                                Ir a la consulta ciudadana
                            </Link>
                        </div>
                    </article>
                </main>
            </div>
        </>
    );
}
