---
title: Consultas
description: Hacer una pregunta con opciones a tu curso, con plazas o sin ellas, y ver quién eligió qué.
sidebar:
  order: 5
---

Disponible desde 0.1.0.

Usa una **consulta** para hacer una pregunta con opciones: el día de una sesión, el tema de un trabajo, una plaza en un taller. La añades como [cualquier otra actividad](/es/teachers/activities/#añadir-contenido), y todo lo suyo está en sus ajustes.

## Prepararla

- **Pregunta**: lo que preguntas, con imágenes y archivos si los necesitas.
- **Opciones**: hasta 100. Cada una tiene un texto y sus **plazas**, que son cuántas personas pueden elegirla; con 0 no hay límite. Cuando una opción se completa nadie más puede elegirla, aunque dos personas lo intenten a la vez.
- **Permitir elegir varias opciones**, y **permitir cambiar la respuesta** o retirarla mientras la consulta esté abierta.
- **Cuándo se ven los resultados**: nunca, después de responder, cuando se cierre la consulta o siempre. Hasta que no respondan tres personas, los resultados sin nombres no se muestran, para que no se pueda saber qué eligió cada una.
- **Mostrar quién eligió cada opción**: quien ve los resultados ve también los nombres. Antes de responder se dice quién verá los nombres. Tú los ves siempre. Cuando alguien ya ha respondido no se puede activar: retira antes las respuestas. Desactivarlo se puede siempre.
- **Apertura** y **Cierre**: fuera de estas fechas las opciones se leen, pero nadie responde. Si una persona o un grupo necesita otras fechas, concédele una [excepción](/es/teachers/activities/#excepciones-para-una-persona-o-un-grupo).

Puedes cambiar las opciones cuando ya hay respuestas, pero no eliminar una que alguien haya elegido. Si dejas menos plazas que respuestas, nadie pierde la suya.

Para que cuente en el progreso del curso, elige **La persona entrega algo** en **Finalización**: se da por hecha cuando responde, y deja de estarlo si retira la respuesta.

## Leer las respuestas

La página de la consulta muestra cuántas personas eligieron cada opción. **Nombres** dice quiénes son.

![Una consulta con tres días: cuántas personas eligieron cada uno, cuántas plazas quedan y el botón que dice sus nombres](../../../../assets/guides/es/choice.png)

La pestaña **Respuestas** lista a las personas del curso con lo que eligió cada una y cuándo. Busca por nombre, o con **Filtros** muestra solo a quienes eligieron una opción, a quienes no han respondido o a un grupo. **Exportar** te da la lista completa en un archivo CSV.

Si la actividad tiene grupos separados, lees las respuestas de los grupos que puedes ver.

## Responder por otras personas

En **Respuestas**, marca hasta 200 personas y pulsa **Responder por ellas** o **Retirar respuestas**. Puedes hacerlo en cualquier momento, también con la consulta cerrada. Las plazas cuentan también para ti: si no hay para todas, no se guarda nada. Cada persona ve en la actividad que alguien del profesorado respondió por ella.

| Permiso | Qué permite | Roles por defecto |
| --- | --- | --- |
| `activity_choice.answers.view` | Ver quién eligió qué y llevarse la lista en un archivo | Administradores, Gestor, Creador de cursos, Profesor, Profesor no editor |
| `activity_choice.answers.manage` | Responder por otras personas y retirar sus respuestas | Administradores, Gestor, Creador de cursos, Profesor |
