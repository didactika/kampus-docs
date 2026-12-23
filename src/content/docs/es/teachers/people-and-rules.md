---
title: Personas, ajustes y reglas de tu curso
description: Dar roles en tu curso, cambiar lo que un rol puede hacer en él, ver el curso como estudiante, sus ajustes, sus reglas y su historial.
sidebar:
  order: 6
---

Disponible desde 0.1.0.

## Dar roles

Además de matricular a personas, puedes dar un rol a alguien en tu curso, en una de sus secciones o en una actividad, durante un periodo o sin fin: por ejemplo, hacer a una compañera profesora sin edición de una sección. Solo puedes dar los roles que el tuyo tiene permitido dar; un profesor puede dar el rol de estudiante, pero no el de gestor. Un rol termina en su fecha o cuando lo quitas, y cada cambio queda registrado.

## Cambiar lo que un rol puede hacer

Una **excepción de permiso** cambia un permiso de un rol en tu curso, en una sección o en una actividad, sin tocar ese rol en ningún otro sitio: por ejemplo, dejar que los estudiantes vean a los participantes de una sola sección. Puedes permitir, denegar o prohibir; lo que se prohíbe no puede deshacerse más abajo. Kampus puede explicar cualquier decisión: qué roles contaron, el valor de cada uno y de dónde vino. Se aplican los mismos límites que al dar roles (consulta [roles y permisos](/es/administrators/roles-and-permissions/)).

## Ver como estudiante

Tu curso, una sección o una actividad se pueden mostrar exactamente como los ve otro rol, por ejemplo un estudiante. Mientras ves como otro rol solo puedes leer, y solo dentro de ese lugar. El inicio y el final quedan registrados. Aún no tiene un botón en Kampus: se ofrece mediante la API.

## Ajustes

Algunos ajustes se pueden cambiar para tu curso o una de sus secciones, si tu rol puede: se aplican ahí y por debajo, salvo que el campus los haya bloqueado. Cada uno muestra de dónde viene su valor, y cada cambio queda registrado con el valor anterior y el nuevo. La [referencia de ajustes](/reference/settings/) los enumera todos.

## Reglas

Una regla hace algo por sí sola cuando ocurre algo en tu curso: «cuando alguien se matricula, añádelo al grupo Nuevos». Tiene un desencadenante, condiciones opcionales y acciones, y actúa en tu nombre, así que solo puede hacer lo que podrías hacer tú. Cada vez que reacciona, Kampus registra si salió bien, falló o se omitió. Cómo funcionan se explica en [personalización](/es/administrators/customisation/#reglas).

## Historial

Los cambios importantes de tu curso, como quitar una matrícula, sobrescribir una calificación o archivar el curso, se escriben en el **registro de auditoría** con quién los hizo y cuándo. Nadie puede cambiar una anotación. Puedes leer las de tu curso si tu rol lo permite.
