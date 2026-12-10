# inicio: portada con dos sectores, funcionario y familia

Rama `feat/inicio`, desde `main` (57dd949, marca Jiala). Solo interfaz.
Pruebas: `npm run check`, `npm run types:check` y `npm test` en `app/`; recorrido real en navegador a 1366 y 390 px.

## Specs

- **S1** Pedido del líder (2026-12-10, 15:45): «Necesito que el inicio de la pagina me muestre con un panel con la misma estetica, como 2 sectores, a un lado si eres funcional, y al otro lado si eres una familia que quiere saber que riesgo tiene tu vivienda o quieres avisar un riesgo, sin perder el diseño que tenemos, eso seria el inicio, hagamoslo».
- **S2** Hoy `/` sin sesión muestra Ciudadanía en su pantalla «inicio» («Tu hogar frente al riesgo», cinco pasos). Esa pantalla pasa a ser la portada con dos sectores, lado a lado desde 900 px y uno sobre otro en un celular (familia primero):
  - **Familia o vecino** («¿Vives en una zona de riesgo?»): tres acciones claras, cada una con una línea que dice qué obtiene:
    1. «Conocer el riesgo de mi barrio»: entra a los cinco pasos que existen hoy, en el paso 1;
    2. «Consultar mi vivienda»: para quien recibió la visita de un funcionario; lleva al formulario de dirección y clave que hoy está dentro del paso 1 («¿Te visitó un funcionario? Consulta tu vivienda»), abierto y con el foco en el primer campo;
    3. «Avisar un riesgo»: la pantalla de reporte que existe hoy.
    Debajo, «Ver la ciudad hoy» y la línea 123 de emergencias, como hoy.
  - **Funcionario** («¿Trabajas en la alcaldía?»): el formulario de ingreso (correo, contraseña, «Entrar», con la espera animada de la diana) dentro del sector, igual al de `/login`, y una línea con qué ve cada rol (Planeación: costos y plan; Campo: visitas). Extrae el formulario de `pages/Login.tsx` a un componente compartido; `/login` sigue existiendo y se ve igual que hoy.
- **S3** Misma estética: marca Jiala, lema «Anticipar para proteger», paleta y tipografía de `design/plancha/DESIGN.md` y de `css/ciudadania.css` y del login (el plano de la ciudad como fondo o franja, filetes de tinta, sin sombras ni degradados nuevos). Barra superior de Ciudadanía (logo, «Emergencias 123»). Pie con la nota de privacidad (Ley 1581) y la política de datos, como hoy.
- **S4** No cambia: los cinco pasos, el reporte, «La ciudad hoy», la política, el servidor, las rutas y los permisos. Quien ya tiene sesión sigue yendo a su panel. Los enlaces existentes a `/publico` y a `/login` siguen funcionando.
- **S5** Accesible: dos regiones con encabezado propio, orden de tabulación lógico, foco visible, contraste del diseño; sin animaciones nuevas salvo la espera del ingreso, que ya respeta `prefers-reduced-motion`.

## Tasks

| ID | Specs | Ruta | Commit |
|---|---|---|---|
| T1 | S2–S5 | Portada con dos sectores; formulario de ingreso compartido | pendiente |
| T2 | S2–S5 | Recorrido real a 1366 y 390 px y despliegue | pendiente |

## Log
