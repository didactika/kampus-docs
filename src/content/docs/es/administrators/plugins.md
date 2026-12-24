---
title: Plugins
description: Instalar un plugin desde un archivo, decidir qué puede hacer, actualizarlo, deshabilitarlo y quitarlo con lo que guarda.
sidebar:
  order: 10
---

Disponible desde 0.1.0.

Un plugin añade algo al campus: un widget para las páginas, unas páginas propias, un tipo de actividad. **Administración › Plugins › Todos los plugins** los muestra todos, por tipo:

| Origen | Qué es |
| --- | --- |
| **Incluido en el campus** | Vino con esta versión de Kampus. Se actualiza con ella, y aquí solo se consulta |
| **Instalado desde un paquete** | Alguien lo instaló aquí desde un archivo, y aquí se actualiza, se deshabilita y se quita |

Busca un plugin por su nombre, o muestra solo los de un tipo, un estado o un origen. Los que te necesitan están arriba: una versión que espera tu decisión, uno que se deshabilitó porque fallaba de forma repetida, uno que el campus no puede poner en marcha. La primera página de la administración también te avisa.

Estas páginas son para quien gestiona los plugins, con `plugins.manage`, en todos los campus de la instalación, porque un plugin funciona en todos ellos.

## Decide de quién aceptas plugins

Quien hace plugins firma sus paquetes. El campus solo acepta un paquete de los editores que tú aceptas, y comprueba que nadie lo ha modificado desde que se firmó.

1. Obtén el **nombre** y la **clave pública** del editor por un medio de confianza, como su sitio web oficial. Una clave que llegó en el mismo mensaje que el paquete no demuestra nada.
2. En **Administración › Plugins › Editores**, elige **Aceptar un editor** y escribe ambos.

Si quitas un editor, sus plugins ya instalados siguen funcionando, pero el campus no acepta ningún paquete nuevo suyo.

Un paquete sin firma se rechaza. El ajuste **Aceptar paquetes sin firma** lo cambia, y es solo para un campus donde se desarrollan plugins.

## Instala un plugin

1. En **Administración › Plugins › Todos los plugins**, elige **Instalar un plugin** y suelta su archivo `.kplugin`, o elígelo.
2. El campus comprueba el paquete antes de que nada suyo funcione. Si lo rechaza, dice por qué, con un detalle para quien hace el plugin.
3. Lee **Lo que solicita hacer**. Todavía no se ha instalado nada.
4. Elige **Aceptar e instalar**, o **Descartar esta versión**.

Al aceptar se pide de nuevo tu contraseña si hace tiempo que iniciaste sesión.

### Lo que solicita hacer

Un plugin solo hace lo que solicitó y tú aceptaste. Se acepta entero: si algo no te convence, descártalo y pregunta a su editor. Lo que tiene más riesgo aparece primero, con el motivo que da el editor:

| Solicita | Qué significa | Riesgo |
| --- | --- | --- |
| **Intercambiar datos con** un sitio | Puede enviar allí todo lo que consulte. Acéptalo solo si confías en ese servicio | Alto |
| **Consultar nombres de personas** | Los nombres que puede ver quien lo utiliza. Son datos personales | Alto |
| **Saber lo que ocurre en el campus** | Se le informa de algunos hechos, como una matrícula, con las personas implicadas | Medio |
| **Consultar cursos** | Los cursos que puede ver quien lo utiliza | Medio |
| **Guardar archivos** | Archivos propios, que muestra a quien ve sus páginas | Medio |
| **Guardar datos propios** | Tablas propias, separadas de los datos del campus | Bajo |
| **Registrar lo que ocurre en él** | Lo que registra está en el [registro de actividad](/es/administrators/settings-and-activity/#registro-de-actividad) | Bajo |
| **Trabajar en segundo plano** | Realiza tareas sin que nadie las solicite | Bajo |

Un plugin nunca ve más que la persona que lo está utilizando, y nunca una contraseña. No puede cambiar los datos del campus.

### Después de instalarlo

- Un **widget** lo puede añadir a las páginas quien las organiza, como cualquier otro. Consulta [personalización](/es/administrators/customisation/).
- Un plugin con **páginas** muestra sus direcciones en su propia página. Añádelas a un menú del campus para tenerlas a mano.
- Sus **permisos** están en la página de cada rol. Revisa quién los tiene. Consulta [roles y permisos](/es/administrators/roles-and-permissions/).
- Sus **ajustes** se abren desde su página.

## Actualiza un plugin

En el menú del plugin, elige **Subir una nueva versión** y suelta el paquete nuevo. Se revisa como cuando lo instalaste, y lo que solicita y la versión anterior no solicitaba aparece marcado como **Nuevo**. La versión anterior sigue funcionando hasta que aceptas.

Lo que guardaba el plugin pasa a la versión nueva. Si no se pueden preparar sus datos, todo queda como estaba. Una versión anterior, o de otro editor, se rechaza.

## Deshabilítalo

**Deshabilitar** detiene un plugin en el momento: sus widgets, sus páginas y su trabajo en segundo plano. Lo que guarda se conserva, con sus ajustes y sus permisos, y continúa desde ahí cuando eliges **Habilitar**. Úsalo cuando dudes de un plugin o quieras detenerlo un tiempo.

Un plugin que falla de forma repetida se deshabilita solo, y se avisa a quien gestiona los plugins. Mira la pestaña **Fallos** de su página antes de habilitarlo de nuevo: tiene lo que no fue bien en los últimos 30 días, que es lo que te pedirá su editor.

## Quítalo

**Quitar** elimina el plugin con todo lo que guarda, y no se puede deshacer. El campus te dice antes cuántos datos y archivos se perderán, y te pide que escribas el nombre del plugin.

- Sus datos se eliminan en el momento, y sus archivos con la siguiente limpieza.
- Donde había un widget o una actividad suya, la página dice que no está disponible. El resto de la página sigue funcionando.
- El [registro de actividad](/es/administrators/settings-and-activity/#registro-de-actividad) conserva quién lo instaló y quién lo quitó.

Si solo quieres detenerlo, deshabilítalo.

## Los datos personales que guarda un plugin

Lo que un plugin guarda sobre una persona es de esa persona, igual que el resto de sus datos. Cuando alguien [solicita sus datos o que se elimine su cuenta](/es/administrators/deletion-and-holds/), se incluye lo que los plugins guardan sobre ella, también si el plugin está deshabilitado.
