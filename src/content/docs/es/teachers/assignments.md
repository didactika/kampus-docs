---
title: Tareas
description: Pedir un trabajo, leer lo que se entrega, calificarlo y devolverlo.
sidebar:
  order: 5
---

Disponible desde 0.1.0.

Añade una tarea como [cualquier otra actividad](/es/teachers/activities/#añadir-contenido). Escribe las **Instrucciones**, elige **Qué se entrega** y ponle sus fechas. Para la mayoría basta con eso.

## Sus ajustes

| Ajuste | Qué hace |
| --- | --- |
| Qué se entrega | Archivos, un texto escrito en Kampus o las dos cosas; y cuántos archivos como máximo |
| Se abre | Antes se leen las instrucciones y no se entrega nada |
| Fecha de entrega | Lo que llega después queda marcado con retraso |
| Último momento para entregar | Después no se admite nada. Sin él, se admiten trabajos con retraso |
| Calificación máxima | Sobre cuánto se califica. Con 0 solo escribes comentarios |

En **Más opciones** están el tamaño y los tipos de los archivos, el máximo de palabras y estos tres:

- **Guardar borradores**: lo que se guarda espera hasta que se entrega, y entonces ya no cambia salvo que se retire la entrega. Sin esta opción, todo lo que se guarda queda entregado.
- **Pedir que se declare que el trabajo es propio**, con el texto de tu campus o con uno tuyo.
- **Calificación para aprobar**, que también puede ser lo que [completa la actividad](/es/teachers/progress/).

## Quién ha entregado

La página de la tarea dice cuántas personas han entregado y cuántos trabajos quedan por calificar. La pestaña **Entregas** las tiene a todas por nombre, con cómo está el trabajo de cada una. Busca un nombre, o muestra solo a quien no ha entregado, a quien entregó con retraso, lo que está por calificar o las personas de un grupo. También se pueden ordenar por el momento en que se entregaron, primero la primera.

![Las entregas de una tarea, con cómo está el trabajo de cada persona y su calificación](../../../../assets/guides/es/submissions.png)

De un borrador se dice que existe, y no se muestra hasta que su autor o autora ya no puede cambiarlo.

## Calificar

**Calificar** abre la primera que espera. A un lado está el trabajo, con los archivos que un navegador puede mostrar abiertos en la página, y al otro su calificación, tus comentarios y lo que ha ocurrido con él.

![El trabajo de una persona con su texto y un archivo, y al lado la calificación y los comentarios](../../../../assets/guides/es/grading-assignment.png)

1. Escribe la calificación y los comentarios. **Adjuntar archivos** devuelve archivos con ellos, como el trabajo con tus anotaciones.
2. Pulsa **Guardar y siguiente**, o `Ctrl` + `Intro` desde cualquier lugar de la página. La siguiente se abre con el cursor en su calificación.

Las flechas de arriba van a la anterior o a la siguiente, entre las de la lista de la que vienes. La calificación llega al momento al [libro de calificaciones](/es/teachers/grades/). Si otra persona calificó el mismo trabajo, o se entregó otra versión mientras lo leías, Kampus te avisa antes de guardar.

Puedes calificar a quien no ha entregado nada. Nadie califica su propio trabajo.

Si el libro de calificaciones tiene las notas ocultas, nadie lee la calificación ni los comentarios hasta que las muestres. Ocúltalas desde el principio si quieres que todo el mundo las lea a la vez.

## Calificar a muchas personas a la vez

Cuando ya sabes las calificaciones, no hace falta abrir el trabajo de cada persona.

**En la lista.** Pulsa **Calificar en la lista** y aparece un campo junto a cada nombre. Escribe una calificación y pulsa `Intro` o la flecha hacia abajo para ir a la siguiente. Puedes buscar, filtrar y pasar de página mientras escribes: **Guardar** las guarda todas juntas. Si alguna no se puede guardar, se queda escrita con el motivo.

![Calificaciones que se escriben en la lista de entregas, con la barra que las guarda](../../../../assets/guides/es/grading-in-the-list.png)

**En una hoja de cálculo.** Está en el menú que hay junto a **Calificar**:

1. **Descargar las calificaciones (CSV)** te da las personas de la lista con sus calificaciones.
2. Escribe las calificaciones en la columna *grade* y guarda el archivo como CSV.
3. **Cargar calificaciones (CSV)** lo lee y te muestra qué calificaciones cambiarían y qué filas se omiten. Nada cambia hasta que las guardas.

![Una hoja de calificaciones antes de guardarla: las que cambian, con la que hay y la del archivo](../../../../assets/guides/es/grades-sheet.png)

Una fila sin calificación no cambia nada, y los comentarios que habías escrito se quedan.

**Descargar las entregas (ZIP)**, en el mismo menú, reúne en un archivo los trabajos de la lista, con una carpeta para cada persona. Los borradores no están en él.

## Devolver un trabajo

**Devolver para que continúe** permite cambiar el trabajo y volver a entregarlo, aunque haya pasado el último momento para entregar. Di qué falta por hacer: se lee encima del trabajo.

## Más tiempo para una persona

Alguien estuvo enfermo, o se le estropeó el ordenador. No hace falta salir de la lista: abre el menú que hay al final de la fila de esa persona, o el que está junto a su nombre mientras lees su trabajo.

- **Dar otras fechas** cambia cuándo tiene que entregar y hasta cuándo se acepta su trabajo. Las demás personas conservan las de la tarea, y puedes escribir el motivo: solo lo lee quien puede cambiar las fechas.
- **Cerrar la entrega** no le admite nada más desde ese momento. **Volver a abrir la entrega** lo deshace.
- **Usar las de la tarea** le quita sus fechas propias.

Sus fechas aparecen bajo su nombre en la lista. Son la [excepción](/es/teachers/activities/#excepciones-para-una-persona-o-un-grupo) de esa persona, así que también están en **Más › Excepciones**. Allí das además más tiempo a un grupo entero.

![Las fechas de una persona: cuándo entrega, hasta cuándo se acepta y el motivo](../../../../assets/guides/es/own-dates.png)

## De qué se avisa

No tienes que escribir a nadie para decirle que:

- se le devolvió el trabajo, o has añadido algo a tus comentarios,
- tiene otras fechas,
- queda menos de un día y no ha entregado.

De una calificación nueva avisa el libro de calificaciones, cuando se puede leer. Si quieres saber de cada trabajo que llega, activa **Trabajo entregado por calificar** en tus [notificaciones](/es/learners/notifications/): viene desactivado, porque en un curso grande son muchos.

| Permiso | Qué permite | Roles por defecto |
| --- | --- | --- |
| `activity_assignment.submit` | Entregar trabajos | Estudiante |
| `activity_assignment.submissions.view` | Ver lo que entregaron otras personas | Administradores, Gestor, Creador de cursos, Profesor, Profesor sin edición |
| `activity_assignment.grade` | Calificarlo y devolverlo | Administradores, Gestor, Creador de cursos, Profesor, Profesor sin edición |
| `activities.exception.manage` | Dar otras fechas a una persona | Administradores, Gestor, Profesor, Responsable de sección |
| `activity_assignment.declaration.manage` | Escribir la declaración del campus | Administradores |
