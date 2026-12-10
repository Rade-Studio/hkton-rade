import type { PanelDatos } from '../../types/panel';
import { Flecha } from './Ciudadania';
import { TIPO, ordenRiesgo } from './comun';
import { FichaZona, type EstadoPasos } from './Pasos';

/** Pantalla «Ya sabes qué hacer» (captura 25). */
export function Fin({
    d,
    s,
    ciudad,
    reporte,
    repasar,
}: {
    d: PanelDatos;
    s: EstadoPasos;
    ciudad: () => void;
    reporte: () => void;
    repasar: () => void;
}) {
    const orden = ordenRiesgo(d);
    const id = s.zona;
    return (
        <section className="civ-pant" aria-labelledby="t-fin">
            <h1 id="t-fin">Ya sabes qué hacer</h1>
            <p className="civ-lead">
                Guarda la Línea 123 en tu celular y repasa con tu familia qué hacer si llueve fuerte.
            </p>
            {id && (
                <div className="civ-resumen">
                    <FichaZona
                        d={d}
                        id={id}
                        dat={`${orden.indexOf(id) + 1}.ª de ${orden.length} zonas con más viviendas en riesgo · ${TIPO[d.zonas[id].tipo]}`}
                        hoy={
                            <p className="civ-hoy">
                                <span
                                    className="civ-pastilla"
                                    style={{ border: '1px solid #4e6a66', color: '#4e6a66' }}
                                >
                                    Sin avisos
                                </span>
                                <span className="civ-suave">Puedes autorizarlos en la visita del funcionario.</span>
                            </p>
                        }
                    />
                </div>
            )}
            <div className="civ-ir">
                <button onClick={ciudad}>
                    <span>
                        La ciudad hoy<small>El clima de hoy y el mapa de las {orden.length} zonas</small>
                    </span>
                    <Flecha />
                </button>
                <button onClick={reporte}>
                    <span>
                        Reportar un riesgo
                        <small>Agua que sube, grietas, fuego o construcciones en zonas de riesgo</small>
                    </span>
                    <Flecha />
                </button>
                <button onClick={repasar}>
                    <span>
                        Repasar los pasos<small>Vuelve al paso 1</small>
                    </span>
                    <Flecha />
                </button>
            </div>
        </section>
    );
}
