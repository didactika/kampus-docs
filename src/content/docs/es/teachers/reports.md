---
title: Informes
description: Quién abrió qué, quién no ha entrado, quién participó en una actividad y quién completó el curso, en un archivo si quieres, y cómo escribir a las personas de una lista.
sidebar:
  order: 8
---

<!-- covers: readReport, exportReport, writeToReport, scheduleReport -->

Disponible desde la 0.1.0.

## Dónde están

En la página de tu curso, **Más › Informes** tiene lo que han hecho en él las personas del curso. Ves los que tu rol te deja leer:

![Los informes de un curso](../../../../assets/guides/es/course-reports.png)

| Informe | Qué dice | Permiso |
| --- | --- | --- |
| **Actividad del curso** | Quién abrió el curso y sus actividades, día por día, lo último primero | `activities.visits.view` |
| **Quién no ha entrado** | Quién participa y no ha abierto el curso desde hace unos días: de un día a un año, una semana al principio | `activities.visits.view` |
| **Participación en una actividad** | Quién participó en la actividad que elijas, y de quién se espera y no lo ha hecho | `progress.view_all` |
| **Finalización del curso** | Quién ha completado el curso y cuándo, y cuánto les falta a los demás | `progress.view_all` |

Los profesores tienen los dos permisos desde el principio, con o sin permiso de edición. En un curso con grupos separados lees solo sobre las personas de tus grupos, salvo que puedas ver todos, y una actividad que no puedes ver no está en ningún informe.

## Encontrar lo que necesitas

![Quién ha participado en una tarea y quién no, con el botón para escribirles](../../../../assets/guides/es/report-participation.png)

Encima de cada lista la acotas: por un nombre, por un grupo, por una actividad, entre dos días o por cuántos días han pasado, según permita cada informe. La dirección de la página conserva lo que elegiste, así que puedes guardarla o enviarla a otro profesor, que la lee con sus propios permisos.

Dos cosas que un informe no da por seguras, porque nadie las sabe:

- **Sin datos desde una fecha** significa que Kampus cuenta las visitas desde ese día y no hay ninguna de esa persona. Lo anterior no se sabe.
- En **Participación en una actividad**, una persona **participó** cuando hizo aquello para lo que es la actividad: en una tarea, cuando la entregó; en una consulta, cuando eligió algo. Algunas actividades, como una página, solo saben quién las abrió, y ahí el informe dice **La ha abierto**.

## Escribirles

En una lista de personas, **Escribirles** envía un mensaje a todas las que están en ella, por ejemplo a quienes no han entregado una tarea. Acota antes la lista, pulsa el botón, escribe el mensaje y envíalo.

- Cada persona lo recibe de ti en su propia conversación, y puede responderte allí.
- No se les dice que estaban en una lista, ni en cuál, ni quién más lo recibió. Tenlo en cuenta al escribir el mensaje.
- Va a quienes están en la lista cuando lo envías. Si alguien no puede recibir mensajes tuyos, se te dice cuántos son, sin sus nombres.
- Un mensaje llega a 500 personas como máximo: si la lista tiene más, la página lo dice y el botón espera a que la acotes. Puedes escribir a 1.000 en una hora.

Necesitas `notify.message.many` en el curso. Los profesores y los gestores lo tienen desde el principio.

## Llevar un informe a un archivo

**Exportar** prepara un archivo con toda la lista, tal como la has acotado, para abrirlo en una hoja de cálculo. Uno largo tarda un poco: puedes salir de la página y volver. Aparece debajo, en **Archivos**, y solo tú puedes descargarlo, durante una semana y mientras puedas leer el informe. Contiene lo que puedes leer en el momento en que se escribe, con las horas del campus.

Necesitas `reports.export`, que los profesores y los gestores tienen desde el principio. Puedes tener cinco archivos preparándose a la vez.

## Recibirlo cada semana o cada mes

**Enviar por correo** hace que el informe llegue solo. Acótalo como lo quieres, pulsa el botón, di cada cuánto y elige quién lo recibe, tú u otras personas:

![Enviar un informe cada semana: cada cuánto y las personas que lo reciben](../../../../assets/guides/es/report-schedule.png)

- **Cada lunes** cuenta la semana anterior; **el primer día de cada mes**, el mes anterior. Sale a las seis de la mañana, con la hora del campus.
- Solo encuentras a personas que pueden leer el informe y llevarlo a un archivo. Pueden recibirlo hasta cincuenta.
- Cada una recibe un archivo propio, con lo que **ella** puede ver, y un correo que lleva hasta él. El correo no contiene nombres ni cifras, y el archivo se elimina al cabo de una semana.
- Si alguien ya no puede leer el informe, no recibe nada y se te dice quién. Si eres tú, deja de enviarse.

Lo que has dejado preparado está debajo del informe, en **Enviado por correo**, donde lo cambias o lo detienes. Solo lo ves tú, y puedes tener veinte.

Necesitas `reports.export`.

## Lo que todavía no puedes hacer

No hay forma de diseñar un informe propio, con las columnas que elijas. Lleva el más cercano a un archivo y sigue en una hoja de cálculo.
