---
title: Foros
description: Hacer que tu curso converse, dar avisos y hacer preguntas que responden todos.
sidebar:
  order: 6
---

Disponible desde 0.1.0.

Usa un **foro** para conversar por escrito con tu curso. Lo añades como [cualquier otra actividad](/es/teachers/activities/#añadir-contenido), y en sus ajustes dices para qué sirve:

| Para qué sirve | Qué ocurre en él |
| --- | --- |
| Debates | Los inicia cualquiera, y responde todo el mundo |
| Avisos | Solo los escribe el profesorado. En los ajustes decides si se pueden responder |
| Un solo debate | Se abre directamente, sin nada que elegir |
| Preguntas | Pregunta el profesorado, y cada persona lee las respuestas de los demás después de dar la suya |

Cuando alguien ha escrito, un foro con varios debates no puede pasar a ser de uno solo, ni al contrario.

![Un foro con sus debates, uno de ellos fijado al principio y otro con mensajes nuevos](../../../../assets/guides/es/forum.png)

## Hacer una pregunta que responden todos

En un foro de **preguntas**, quien no ha respondido solo encuentra que falta su respuesta. Kampus no le dice cuántas personas han respondido, quién fue la última ni nada que muestre lo que escribieron los demás, tampoco en la lista ni en la búsqueda. Tú lees todas las respuestas desde el principio. Cuando se cierra el foro, o cierras la pregunta, todo el mundo lee las respuestas.

## Trabajar en grupos

Si la actividad tiene grupos separados, cada grupo lee sus debates y los que son para todos. Al iniciar uno eliges para qué grupos es: cada grupo recibe su propio debate con el mismo texto, y así cada uno responde por su lado. Sin grupos, es para todas las personas.

## Escribir

El texto tiene las mismas herramientas que cualquier otro texto del curso, y un mensaje puede llevar archivos. Puedes modificar o eliminar tu mensaje durante unos minutos después de enviarlo. El mensaje dice entonces que se ha editado.

Esos minutos los decide el campus, y la categoría y el curso pueden tener otros: abre los ajustes del curso y busca **Minutos para modificar o eliminar un mensaje**.

Para responder a una sola persona, responde a su mensaje y marca **Solo para**. Leen la respuesta esa persona y el profesorado. Nadie más sabrá que existe.

## Límites

En **Más opciones**, dentro de los ajustes del foro:

- **Cada persona inicia un solo debate**.
- **Archivos en cada mensaje** y su tamaño máximo.
- **Días sin mensajes para cerrar un debate**: se cierra solo, y se abre si alguien del profesorado vuelve a escribir en él.
- **Mensajes que puede escribir cada persona** en unas horas, para quien escribe sin pausa. No se aplica al profesorado.

**Se cierra** termina el foro en una fecha: se lee, pero no se escribe. Para una persona o un grupo con otra fecha, concede una [excepción](/es/teachers/activities/#excepciones-para-una-persona-o-un-grupo).

## Mantenerlo en orden

El menú de un debate te permite **fijarlo al principio**, antes de los demás, y **cerrarlo**. Un debate cerrado se lee, y solo escribe en él quien puede cerrarlo.

También puedes modificar o eliminar los mensajes de otras personas desde el menú de cada uno:

- Un mensaje que modificas dice que lo has editado tú. **Ver cómo era antes** muestra su texto antes de cada cambio; solo lo ve quien modera el foro.
- Un mensaje con respuestas deja su lugar, que dice que se eliminó un mensaje. Si no tiene respuestas, no queda nada de él.
- Eliminar el mensaje que inicia un debate elimina todo el debate.

| Permiso | Qué permite | Roles por defecto |
| --- | --- | --- |
| `activity_forum.discussion.start` | Iniciar debates | Administradores, Gestor, Creador de cursos, Profesor, Profesor no editor, Estudiante |
| `activity_forum.message.answer` | Responder | Administradores, Gestor, Creador de cursos, Profesor, Profesor no editor, Estudiante |
| `activity_forum.discussion.lead` | Escribir avisos y preguntas, y leer todas las respuestas | Administradores, Gestor, Creador de cursos, Profesor, Profesor no editor |
| `activity_forum.message.answer_privately` | Responder a una sola persona, y leer esas respuestas | Administradores, Gestor, Creador de cursos, Profesor, Profesor no editor |
| `activity_forum.message.manage` | Modificar y eliminar los mensajes de otras personas, y ver cómo eran antes | Administradores, Gestor, Creador de cursos, Profesor, Profesor no editor |
| `activity_forum.discussion.pin` | Fijar un debate al principio | Administradores, Gestor, Creador de cursos, Profesor, Profesor no editor |
| `activity_forum.discussion.close` | Cerrar debates, y escribir en los cerrados | Administradores, Gestor, Creador de cursos, Profesor, Profesor no editor |
