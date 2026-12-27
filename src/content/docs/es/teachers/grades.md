---
title: Calificaciones
description: Organizar los registros de calificación del curso, poner notas, sobrescribirlas y bloquearlas, y qué ve el alumnado.
sidebar:
  order: 7
---

Disponible desde 0.1.0.

## Dónde está

La pestaña **Calificaciones** de tu curso tiene cuatro partes:

| Pestaña | Qué haces ahí |
| --- | --- |
| **Calificador** | Una tabla con una fila por persona y una columna por cada cosa calificada. Escribe una calificación en su celda. El menú de la celda la sobrescribe, la bloquea, la oculta y muestra su historial |
| **Configuración** | Las categorías y los registros de calificación: su orden, cómo se agrega cada uno, su peso, su rango, la calificación para aprobar y las fórmulas |
| **Escalas y letras** | Cómo se muestran las calificaciones, y las palabras y las letras con las que se califica |
| **Exportaciones** | Pedir las calificaciones en un archivo, y descargarlo cuando esté listo |

Un estudiante que abre la misma página solo ve sus propias calificaciones.

![El calificador de un curso, con tres personas, un examen oral, la participación calificada con palabras, un ensayo y el total del curso](../../../../assets/guides/es/grader-report.png)

En un curso con grupos separados lees, cambias y exportas solo las notas de las personas de tus grupos, salvo que puedas ver todos los grupos.

## Los registros de un curso

Los registros de un curso forman un árbol. Arriba está el propio curso, con su total; dentro añades categorías para agrupar lo que se califica, y cada categoría tiene un total propio. Un **registro de calificación** es una cosa calificada: un elemento manual que defines (un examen oral, la participación) o una de las notas que da una actividad, que Kampus crea cuando la actividad la declara. En **Configuración**, **Añadir una categoría** y **Añadir un registro de calificación** los crean. Aquello con lo que califica un registro es su **Tipo de calificación**:

| Tipo | Cómo calificas |
| --- | --- |
| **Número** | Un número entre una **Mínima** y una **Máxima**, con una nota **Para aprobar** opcional |
| **Escala** | Una palabra de una [escala](#escalas-y-letras), como «Bien» |
| **Texto** | Un comentario. No tiene valor |

Solo los registros con números cuentan en los totales. El tipo y la escala no se pueden cambiar cuando alguien ya tiene una calificación.

Un registro tiene también un **Peso**, y puede ser **Crédito adicional**. Los botones para subir y bajar cada registro fijan el orden de las columnas del calificador. Mediante la API un registro puede tener además un multiplicador y un desplazamiento; la nota que cuenta es entonces la nota multiplicada y desplazada, mantenida dentro del rango del registro.

Al eliminar una categoría, sus registros pasan antes a la categoría superior, con sus calificaciones. Una categoría que contiene otras categorías, o registros bloqueados, no se puede eliminar hasta que elimines esas categorías o desbloquees esos registros. Los registros manuales se pueden borrar; los de una actividad desaparecen con ella, y un total con su categoría.

## Poner notas

En **Calificador**, elige una celda y escribe la nota: Intro la guarda y Escape la deja como estaba. En un registro que califica con una escala, eliges una de sus palabras. **Buscar a una persona** busca un nombre en todo el curso, y **A quién mostrar** elige entre quienes **Participan**, que es lo habitual, quienes **Ya no participan** y **Todas las personas**. Una lista larga viene en páginas. La dirección de la página conserva lo que elegiste, así que puedes guardarla o compartirla.

Una aplicación puede poner las notas de varias personas a la vez mediante la API: hasta 500 de una vez, todas o ninguna. Enviar de nuevo la misma nota no cambia nada, así que una importación se puede repetir sin riesgo. Cada cambio se guarda como una entrada con su origen (la actividad, tú, una importación), quién lo hizo y cuándo, y **Historial**, en el menú de la celda, es esa lista de entradas.

## Sobrescribir, bloquear y ocultar

Están en el menú de cada celda:

- **Sobrescribir** una nota sirve cuando la actividad dio una que quieres sustituir, con un comentario si quieres. La tuya cuenta hasta que elijas **Quitar la sobrescritura**, aunque la actividad envíe después una nota nueva; la nota de la actividad se conserva a su lado.
- **Bloquear** protege una nota, o un registro entero, en **Configuración**, para detener todos los cambios en él y en sus notas; **Desbloquear** permite volver a cambiar. Enviar la misma nota a una bloqueada no es un cambio y se acepta; una distinta se rechaza.
- **Ocultar a la persona** hace que no vea la nota hasta que elijas **Mostrar a la persona**; tú la sigues viendo. Mediante la API, un registro o una nota se puede ocultar hasta una fecha.
- **Dejar fuera de los totales** conserva la nota, pero deja de contar para esa persona. **Contar en los totales** la recupera.

## Qué ve cada persona

El alumnado ve sus propias notas cuando están visibles, y la estructura de los registros. Quien puede ver las notas de todos las obtiene en el informe del calificador, que carga una página de personas cada vez; las notas ocultas solo las ve quien puede ver contenido oculto. La misma regla se aplica allí donde aparecen notas, así que una nota oculta nunca se filtra por otra vista.

## Totales

Cada categoría y el curso tienen un **total** que Kampus calcula con las notas de lo que contienen; un total no se califica a mano, aunque puedes sobrescribirlo como cualquier nota. El cálculo se hace en segundo plano poco después de que cambie una nota o un ajuste, así que un total puede tardar unos segundos. Elige cómo suma una categoría su contenido con su **Método de cálculo**:

| Método | Cómo cuenta |
| --- | --- |
| **Media** | Cada elemento vale lo mismo, como proporción de su propio máximo |
| **Media ponderada** | Cada elemento cuenta según su peso |
| **Media ponderada por el máximo** | Cada elemento cuenta según su rango, de modo que uno más grande pesa más |
| **Suma** | Las notas se suman tal cual; el máximo del total es la suma de los máximos |
| **Mediana**, **La más baja**, **La más alta**, **La más frecuente** | La proporción central, la menor, la mayor o la más frecuente |

Con **Solo cuentan las calificaciones dadas**, una nota vacía se deja fuera del total; sin ello, cuenta como cero. El **Crédito adicional** suma al total sin subir su máximo. **Más bajas que no cuentan** y **Más altas que cuentan** dicen cuántas notas se descartan o se conservan, una cosa o la otra; valen para todos los métodos salvo **Suma**, **La más baja** y **La más alta**, y cuando dos notas empatan se descarta primero el elemento con el máximo mayor. Un total que suma algo oculto también se oculta, de modo que el alumnado nunca ve un número que delate una nota oculta.

## Escalas y letras

![Las escalas y letras de un curso, con cómo se muestran las calificaciones, sus decimales y una escala](../../../../assets/guides/es/scales-and-letters.png)

La pestaña **Escalas y letras** tiene tres partes:

- **Cómo se muestran las calificaciones**: en puntos, como porcentaje o con letras, y con cuántos decimales. La nota que se guarda no cambia nunca, solo cómo la leen las personas del curso.
- **Escalas**, para calificar con palabras. **Añadir una escala** pide su **Nombre** y sus **Valores**, uno en cada línea del más bajo al más alto. Después la eliges en **Configuración**, en un registro del tipo **Escala**.
- **Letras**, desde qué porcentaje se aplica cada una. **Definir las letras** fija las de tu curso.

Tu curso parte de las escalas y letras de tu campus, marcadas como **Definida en un nivel superior**. **Adaptar aquí** hace tu propia versión para el curso. Cambiar los valores de una escala nunca toca las notas ya puestas: los registros que la usan conservan los que tenían. [Calificación](/es/administrators/grading/) explica cada parte por completo.

## Fórmulas

Un registro que añades a mano, o el total de una categoría o del curso, puede calcular sus notas con una fórmula. **Fórmula** la abre, en **Configuración**: elige un registro para añadirlo, o escribe los otros registros que lee como `[[` más el id del registro más `]]`, y los combinas con números, `+`, `-`, `*`, `/`, paréntesis y las funciones `min`, `max`, `sum`, `average`, `round` (con los decimales que quieras), `floor`, `ceil` y `abs`. Por ejemplo, una nota final en la que el examen cuenta doble: `round(([[examen]] * 2 + [[ensayo]]) / 3, 1)`, con los ids de ambos registros en lugar de los nombres.

Kampus calcula las fórmulas junto con los totales, después de los registros que leen, y siempre dentro del rango del registro. Si alguno de los registros que lee no tiene nota, la fórmula no da nota en lugar de dar una equivocada. Se rechaza al guardarla una fórmula que se leería a sí misma, directamente o a través de un total, y también una que lea un registro de otro curso. Mientras un registro tiene fórmula no puedes escribir sus notas a mano, aunque sí sobrescribir una. No se puede borrar un registro que lee una fórmula hasta que cambies esa fórmula.

## Exportar notas

En **Exportaciones**, **Exportar las calificaciones** pide un archivo con las notas del curso; necesitas `records.export`. A los pocos minutos descargas un archivo CSV con una línea por persona, su nombre y una columna por registro, con lo que puedes ver en ese momento. Solo tú puedes descargarlo, durante una semana; después desaparece y puedes pedirlo otra vez.

## Cuando alguien deja el curso

Las notas nunca se borran cuando termina una matrícula. El informe del calificador y las exportaciones muestran a quien participa ahora; una exportación incluye a quien se fue si activas **Incluir a quienes ya no participan**, y cada línea dice si la persona sigue activa. Si se vuelve a matricular, sus notas están como estaban.

| Permiso | Qué permite | Roles por defecto |
| --- | --- | --- |
| `records.view_own` | Ver las propias notas y la estructura de los registros | Todas las personas del curso |
| `records.view_all` | Ver las notas de todos y el informe del calificador | Profesorado, profesorado sin edición, gestores, administradores |
| `records.view_hidden` | Ver registros y notas ocultos | Profesorado, gestores, administradores |
| `records.grade` | Poner notas | Profesorado, profesorado sin edición, gestores, administradores |
| `records.override` | Sobrescribir notas | Profesorado, gestores, administradores |
| `records.lock` | Bloquear y desbloquear registros y notas | Profesorado, gestores, administradores |
| `records.hide` | Ocultar registros y notas hasta una fecha | Profesorado, gestores, administradores |
| `records.manage` | Añadir y cambiar categorías y registros | Profesorado, gestores, administradores |
| `records.export` | Exportar las notas de un curso | Profesorado, gestores, administradores |
