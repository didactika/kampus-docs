---
title: Actividades y materiales
description: Añadir actividades y materiales a tu curso, colocarlos y moverlos, y recuperar lo que borras.
sidebar:
  order: 3
---

Disponible desde 0.1.0.

## El editor del contenido

En la página de tu curso, **Editar el contenido** abre **Contenido del curso**, con todas las secciones y lo que tienen.

![El contenido de un curso, con sus secciones, sus actividades y los botones para mover, editar, copiar y eliminar cada una](../../../../assets/guides/es/course-content.png)

- **Añadir una sección**, o una dentro de otra. **Añadir una actividad o un material** muestra lo que ofrece tu campus, en actividades y materiales.
- **Arrastra** para cambiar el orden o llevar algo a otra sección. Los botones de cada elemento lo suben y lo bajan desde el teclado, lo muestran u ocultan, lo copian y lo mueven a la papelera.
- **Editar** abre lo que es: su título, si los participantes lo ven, su contenido o su archivo, y qué debe hacer una persona para que cuente como hecho.
- Las condiciones de acceso también se ponen ahí, las de una actividad y las de una sección entera: consulta [más abajo](#restringir-el-acceso).

Lo que cambias se guarda al momento, y la página del curso lo muestra.

## Añadir contenido

Cada sección de tu curso contiene **módulos de curso**: las actividades que la gente hace y los materiales que lee. Añades uno eligiendo su tipo, dándole un título y colocándolo en una sección, el primero, el último o junto a otro. Kampus trae estos:

| Tipo | Qué es |
| --- | --- |
| Página | Una página de texto, con títulos, listas, tablas, enlaces, imágenes, sonido, vídeo y ficheros |
| Fichero | Un fichero para leer en la página o para descargar, como un programa o unas diapositivas |
| Carpeta | Ficheros reunidos, para abrirlos uno a uno o descargarlos de una vez |
| Enlace | Una dirección de otro sitio, de correo o de teléfono |
| Etiqueta | Un texto entre las actividades, que se lee en el contenido del curso |
| Consulta | Una pregunta con opciones, con plazas o sin ellas, y quién eligió qué |
| Encuesta | Varias preguntas, con nombre o sin él, y lo que suman las respuestas |

[Carpetas, enlaces y etiquetas](/es/teachers/materials/), [consultas](/es/teachers/choices/) y [encuestas](/es/teachers/surveys/) explican lo particular de cada uno.

Para poner una imagen o un fichero en una página, pulsa su botón en la barra del editor, o arrástralo o pégalo donde lo quieras. Una imagen se ve en su sitio, y cualquier otro fichero como un enlace con su nombre. Describe cada imagen cuando el editor lo pida, para quien no la ve. Quien puede abrir la página puede abrir lo que tiene dentro, y nadie más.

Los plugins añaden más tipos, y aparecen en la misma lista.

De cada módulo de curso eliges si está **visible**, **oculto** o **visible solo un tiempo**, y si aparece en la página del curso. Un módulo oculto, o en una sección oculta, no lo ven los alumnos; tú lo sigues viendo, marcado como oculto. El fichero de un material lo puede leer exactamente quien puede ver el material.

## Cambiar, mover y copiar

Puedes editar un módulo de curso cuando quieras; si otra persona lo cambió mientras tanto, Kampus te avisa en vez de pisar su trabajo. Mueve un módulo a otro lugar de su sección, o a otra sección del mismo curso; cópialo a cualquier sección, y la copia se lleva los ajustes, los ficheros, los permisos que diste en él, sus notas del libro de calificaciones y lo que lo completa, y nada de lo que hizo la gente. Sus ficheros no ocupan más espacio.

## Empezar de nuevo una actividad

Una actividad puede empezar de nuevo, para otro grupo o después de una prueba. Lo que hizo la gente se va: lo que entregaron, sus notas y su progreso. Lo que preparaste se queda: los ajustes, los ficheros, las condiciones y las excepciones que concediste. Si una nota suya está bloqueada, no se quita nada y se te avisa. Elige **Empezar de nuevo** en el menú de la actividad: antes de hacerlo, Kampus dice qué se va y qué se queda.

## La papelera

Borrar un módulo de curso lo envía a la papelera del curso, donde está 30 días. Desde ahí puedes restaurarlo al lugar donde estaba, mientras su sección siga existiendo. Pasados los 30 días Kampus lo elimina para siempre, con su fichero; si eliminarlo falla, se queda en la papelera con el motivo para que lo veas.

## Excepciones para una persona o un grupo

Algunos tipos, como los cuestionarios y las tareas, permiten dar a una persona o a un grupo otra fecha de apertura o de cierre, de entrega o límite, otro tiempo máximo u otro número de intentos, sin cambiar la actividad para el resto. Cada persona o grupo tiene como mucho una excepción por módulo de curso; conceder otra la reemplaza, y puedes añadir un motivo. Kampus decide qué se aplica a alguien en este orden, ajuste por ajuste: su propia excepción, luego la más generosa de las excepciones de los grupos a los que pertenece (la apertura más temprana, el cierre más tardío, el límite mayor) y por último la propia actividad. Un tipo que no admite excepciones, como una página, las rechaza.

## Restringir el acceso

Puedes decir quién puede abrir un módulo de curso, o todo lo que hay en una sección, con **condiciones de acceso**. Cada condición es una de estas:

| Condición | Se cumple cuando |
| --- | --- |
| Fecha | Ahora es después de un momento, antes de un momento, o entre ambos |
| Grupo | La persona pertenece a un grupo que eliges, a uno de los grupos de una agrupación o a cualquier grupo del curso |
| Perfil | Un campo de su perfil (nombre, nombre visible, idioma, zona horaria) es, no es, contiene, empieza o acaba por un valor, o está vacío |
| Progreso | Otro módulo del curso está hecho, sin hacer, aprobado o suspendido |
| Nota | Una nota del curso llega al menos a un porcentaje de su rango, queda por debajo de otro, o entre ambos |

Las combinas en un árbol: **todas**, **alguna** o **ninguna** de ellas, y puedes anidarlas hasta diez niveles. Las condiciones de una sección se aplican a todos los módulos que contiene y a los de sus subsecciones, junto con las suyas propias.

Cuando alguien no cumple las condiciones, eliges si sigue viendo el módulo en la lista, sin su contenido, para que sepa qué le falta, o si no lo ve en absoluto. Las notas y el progreso se leen tal y como Kampus los guarda, aunque la persona todavía no pueda ver su nota. El profesorado, y quien tenga `activities.conditions.ignore`, abre todo.

Borrar un módulo del que depende una condición de progreso se rechaza, para que nunca rompas un itinerario por accidente; también puedes elegir quitar esas condiciones al borrarlo. Si se borra un grupo, una agrupación o una nota de la que depende una condición, esa condición ya no se puede cumplir: el árbol la muestra como rota y el módulo sigue cerrado hasta que la arregles.

| Permiso | Qué permite | Roles por defecto |
| --- | --- | --- |
| `activities.module.manage` | Añadir, cambiar, mover, copiar, borrar y restaurar módulos de curso | Administradores, Gestor, Profesor, Responsable de sección |
| `activities.exception.manage` | Conceder, cambiar y quitar excepciones de fechas, tiempos máximos e intentos | Administradores, Gestor, Profesor, Responsable de sección |
| `activities.conditions.manage` | Poner y quitar las condiciones de acceso de módulos y secciones | Administradores, Gestor, Profesor, Responsable de sección |
| `activities.conditions.ignore` | Abrir los módulos digan lo que digan sus condiciones | Administradores, Gestor, Profesor, Responsable de sección |
