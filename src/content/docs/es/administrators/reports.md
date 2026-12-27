---
title: Informes del campus
description: Quién lleva tiempo sin entrar, cuántas cuentas y matrículas trae cada mes, y cuánto espacio ocupa cada curso.
sidebar:
  order: 12
---

<!-- covers: readReport, exportReport, writeToReport, scheduleReport -->

Disponible desde la versión 0.1.0.

**Administración › Informes** cuenta en cifras cómo se usa el campus. Ves los informes que tus roles te permiten leer:

| Informe | Qué cuenta | Permiso |
| --- | --- | --- |
| **Quién no ha entrado** | Las cuentas activas cuya persona lleva unos días sin entrar en el campus, primero las que más tiempo llevan | `identity.account.read` |
| **Cuentas nuevas por mes** | Cuántas cuentas se crearon cada mes, y cuántas había hasta entonces | `identity.account.read` |
| **Matrículas nuevas por mes** | Cuántas matrículas se hicieron cada mes, de cuántas personas y en cuántos cursos | `enrol.enrolment.read` |
| **Almacenamiento por curso** | Cuánto ocupan los archivos de cada curso, primero el que más ocupa | `files.quota.manage` |

![Las cuentas del campus por mes, con el botón que prepara un archivo](../../../../assets/guides/es/campus-report.png)

Encima de cada lista la acotas: por un nombre, entre dos días o por los días que han pasado. La dirección de la página conserva lo que elegiste. Lo que cada curso cuenta de sus personas está [en el curso](/es/teachers/reports/).

## Qué significan las cifras

- **Los días y los meses son los del campus**, en [su zona horaria](/es/administrators/customisation/#la-zona-horaria-de-tu-campus). Elígela antes de comparar meses.
- Una persona **ha estado en el campus** cuando lo usa con su sesión abierta, no solo cuando la inicia. Crear o importar una cuenta no cuenta.
- De una persona de la que no se registró nada, el informe dice **Sin datos desde** una fecha. No sabe qué pasó antes.
- Lo que se creó y se borró después sigue contando en el mes en que se creó, y un mes en el que no pasó nada está en la lista.

## Escribirles

Desde **Quién no ha entrado**, **Escribirles** envía un mensaje a todas las personas de la lista, a cada una en su propia conversación y sin decirles en qué lista están. Llega a 500 personas como máximo, así que acota antes una lista más larga. Necesitas `notify.message.many`, que los gestores tienen desde el principio. Lo demás es como [en un curso](/es/teachers/reports/#escribirles).

## En un archivo

**Exportar** prepara la lista entera, tal como la has acotado, para una hoja de cálculo. Aparece debajo del informe cuando está lista, solo tú puedes descargarla y se elimina al cabo de una semana. Necesitas `reports.export`, que los gestores tienen desde el principio.

Un archivo con personas contiene datos personales: no lo guardes más tiempo del que lo necesites. En Kampus se elimina solo; en tu ordenador, no.

## Cada semana o cada mes

**Enviar por correo** hace que un informe llegue solo cada lunes o el primer día de cada mes, a ti y a quien más pueda leerlo, cada persona con un archivo de lo que puede ver. Cómo funciona, y cómo detenerlo, se cuenta en [los informes de un curso](/es/teachers/reports/#recibirlo-cada-semana-o-cada-mes).

## Cuánto se conservan las visitas

Lo que cada persona abrió en cada curso se conserva un año, o lo que digas en **Cursos › Actividades**. Con 0 se conserva tanto como la cuenta. Lo más antiguo se elimina cada noche, y los informes dejan de contarlo.

## Lo que todavía no hay

No puedes diseñar un informe propio ni instalar uno como plugin. Para cruzar los datos de otra manera, lleva un informe a un archivo o lee la [API HTTP](/es/integrators/) desde tu herramienta de informes.
