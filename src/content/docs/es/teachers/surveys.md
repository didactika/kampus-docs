---
title: Encuestas
description: Hacer varias preguntas a tu curso, con nombre o sin él, y leer lo que respondió la gente.
sidebar:
  order: 6
---

Disponible desde 0.1.0.

Usa una **encuesta** para saber qué piensa o qué necesita la gente: cómo fue una unidad, cuántas horas estudió, qué cambiaría. Sus respuestas se suman y nadie recibe una calificación. Para una sola pregunta con plazas, usa una [consulta](/es/teachers/choices/).

La añades como [cualquier otra actividad](/es/teachers/activities/#añadir-contenido), decides en sus ajustes cómo se responde y escribes sus preguntas en la pestaña **Preguntas**.

## Con nombre o sin él

Una encuesta nueva tiene **respuestas anónimas**. Nadie puede saber quién dio cada una, ni tú ni quien administra el campus:

- Ves cuántas personas han respondido, pero no quiénes, y nada por grupos. Si responder completa la encuesta, el progreso del curso sí muestra quién la ha hecho, nunca lo que respondió.
- Hasta que no responden tres personas nadie ve los resultados, porque sería fácil saber qué dijo cada una.
- Después, las respuestas nuevas entran juntas, en grupos de tres. **Resultados** y **Respuestas** dicen cuántas están en espera. Si cada una entrase sola, quien lea los resultados y el progreso del curso el mismo día podría saber de quién es.
- Al cerrarse la encuesta, por su fecha o a mano, entran también la una o las dos que seguían en espera, para que no se pierda ninguna. Entran sin una tercera: no la cierres a mano para verlas antes, porque podrías saber de quién son.
- Una respuesta no se puede cambiar una vez enviada.

Desactívalo si necesitas saber quién dice qué. Antes de responder se avisa de qué tipo de encuesta es. Cuando alguien ya ha respondido no puedes cambiarlo, porque es lo que se le prometió: tendrías que [empezar de nuevo la encuesta](/es/teachers/activities/#empezar-de-nuevo-una-actividad), que borra las respuestas.

## Escribir las preguntas

En **Preguntas**, pulsa **Añadir** y elige qué añadir. La pregunta se abre para que la escribas, y la siguiente se coloca detrás.

| Tipo | Úsalo para |
| --- | --- |
| Opciones | Una respuesta entre varias, o todas las que correspondan |
| Escala | Un punto de menor a mayor. Cada uno tiene un valor, y los resultados dicen la media |
| Número | Una cantidad, con un valor mínimo y uno máximo si quieres |
| Respuesta escrita | Una frase, o varias líneas |
| Sección nueva | Un paso de la encuesta, con su título: lo que sigue se muestra en una página aparte |
| Texto sin pregunta | Una explicación, con imágenes y archivos |

Elige **Es obligatorio responder** en las preguntas de las que no puedas prescindir. Los botones de cada pregunta la mueven, la duplican o la eliminan. Nada cambia para los demás hasta que pulsas **Guardar**.

![Las preguntas de una encuesta, una de ellas abierta con sus opciones](../../../../assets/guides/es/survey-questions.png)

### Preguntar solo a algunas personas

En **Cuándo se pregunta**, elige una respuesta a una pregunta anterior. La pregunta aparece solo a quien eligió esa respuesta. Si lo haces en una sección, vale para todo lo que contiene.

### Cuando alguien ya ha respondido

Aún puedes reescribir preguntas, moverlas y añadir otras. Lo que no puedes es eliminar una pregunta que tiene respuestas, ni una opción que alguien eligió.

### Volver a usar las preguntas

El menú **Más acciones** ofrece dos formas:

- **Guardar como plantilla** conserva las preguntas con un nombre, para este curso, su categoría o todo el campus, según lo que puedas hacer allí. En otra encuesta, **Usar una plantilla** las añade.
- **Guardar en un archivo** y **Añadir desde un archivo** las llevan a otro campus.

Los archivos de los textos no viajan con ellas.

## Leer los resultados

La pestaña **Resultados** muestra, de cada pregunta, cuántas personas eligieron cada opción, la media y cómo se reparten los números, o las respuestas escritas. Si hay pocos números distintos se cuentan uno a uno; si hay muchos, por tramos. En una encuesta con nombre puedes mirar un solo grupo.

![Los resultados de una encuesta, con una barra para cada opción y la media de una escala](../../../../assets/guides/es/survey-results.png)

La pestaña **Respuestas** las tiene una a una: en una encuesta con nombre, por persona, con si ha respondido o no. **Exportar** te las da todas en un archivo CSV.

En los ajustes puedes mostrar los resultados **a quienes han respondido**. Ven los totales y las medias, nunca las respuestas escritas.

## Recordar a quienes faltan

En **Resultados** ves cuántas personas han respondido. **Enviar un recordatorio** avisa a las demás, y puedes hacerlo una vez al día mientras la encuesta esté abierta. En una encuesta anónima también funciona, y no se te dice quiénes son.

| Permiso | Qué permite | Roles por defecto |
| --- | --- | --- |
| `activity_survey.questions.manage` | Escribir las preguntas | Administradores, Gestor, Creador de cursos, Profesor |
| `activity_survey.responses.view` | Leer los resultados y las respuestas | Administradores, Gestor, Creador de cursos, Profesor, Profesor no editor |
| `activity_survey.responses.manage` | Enviar recordatorios y eliminar respuestas | Administradores, Gestor, Creador de cursos, Profesor |
| `activity_survey.templates.manage` | Guardar y eliminar plantillas | Administradores, Gestor, Creador de cursos, Profesor |
