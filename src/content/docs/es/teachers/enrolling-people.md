---
title: Matricular a personas
description: Las formas de acceso a un curso, matricular a mano, claves y aprobaciones, grupos del sistema, grupos, y suspender o quitar matrículas.
sidebar:
  order: 2
---

Disponible desde 0.1.0.

## Participantes

La pestaña **Participantes** de tu curso tiene todo sobre quién participa, en cuatro partes:

![Los participantes de un curso, con la forma en que entró cada uno, su estado y el botón para matricular personas](../../../../assets/guides/es/participants.png)

| Pestaña | Qué haces ahí |
| --- | --- |
| **Personas** | Ver quién participa, con su estado, sus fechas y [cuándo entró por última vez](#cuándo-entró-cada-persona-por-última-vez). **Matricular personas** las busca por su nombre y las matricula, hasta una fecha si quieres. Elige una o varias para **Suspender**, **Activar** o **Dar de baja** |
| **Formas de acceso** | Añadir, cambiar y desactivar las formas de entrar en el curso |
| **Solicitudes** | **Aprobar** o **Rechazar** a quienes pidieron entrar. Dice cuántas esperan |
| **Grupos** | Crear los grupos y los conjuntos de grupos, y decir quién pertenece a cada uno |

Solo ves las pestañas que tu rol te permite usar.

## Formas de acceso

![Las formas de acceso a un curso: a mano, con clave y con aprobación](../../../../assets/guides/es/ways-in.png)

Las personas participan en tu curso mediante sus formas de acceso. **Añadir una forma de acceso** pregunta cómo entran las personas:

- **Matriculadas a mano**: matriculas tú a las personas, una o muchas a la vez; Kampus te dice qué pasó con cada una.
- **Se matriculan ellas mismas**: la página del curso se la ofrece a quien aún no participa. Puede pedir una clave, esperar tu aprobación, o las dos cosas.
- **Miembros de un grupo del sistema**: los miembros de un grupo de tu campus, como una promoción. Kampus matricula a quien entra en el grupo y quita a quien sale; no los matriculas ni los quitas a mano. **Sincronizar** lo hace al momento.
- **Abierto a invitados**: las personas leen el curso sin matricularse. Mira [más abajo](#invitados).

Cada una tiene un nombre, que leen las personas, y, salvo la de invitados, da un rol (estudiante, por ejemplo). También puede tener:

| Campo | Qué hace |
| --- | --- |
| **Abierta desde** y **Abierta hasta** | Solo se puede entrar entre estas fechas |
| **Días de matrícula** | Las matrículas terminan tantos días después de empezar, salvo que indiques un fin |
| **Al terminar una matrícula** | **Suspenderla** (lo habitual), **Conservarla sin el rol** o **Dar de baja a la persona**; las calificaciones y el progreso se conservan siempre |
| **Plazas** | No más personas que estas, aunque muchas entren a la vez |
| **Clave de matriculación** | Se pide a quien se matricula |
| **Cada solicitud espera una decisión** | Las personas piden entrar y tú decides |
| **Permite participar en el curso** | Desactivada, detiene la participación que da sin borrar nada |

Solo puedes añadir una forma de acceso que dé un rol que tú puedas dar: un profesor puede matricular estudiantes, pero no gestores. Eliminar una quita sus matrículas, y los roles y grupos que trajeron; las calificaciones y el progreso se conservan.

### Claves

**Claves**, junto a una forma de acceso en la que las personas se matriculan ellas mismas, fija la clave de todo el curso y una para cada grupo. Quien escribe la clave de un grupo entra en el curso y en ese grupo. Una clave nueva sustituye a la anterior y no se vuelve a mostrar, así que apúntala antes de guardarla.

### Invitados

Con **Abierto a invitados**, quien puede ver el curso lee su contenido sin matricularse, desde la fecha y hasta la fecha que fijes si quieres. Los invitados solo leen: no pueden entregar nada, no pertenecen a ningún grupo y no aparecen en ninguna lista, calificación ni informe. Si el curso permite además que las personas se matriculen ellas mismas, su página se lo sigue ofreciendo.

Desactívala, o elimínala, y el curso vuelve a ser solo para quienes participan. Lo que puede ver quien no ha iniciado sesión lo decide quien administra el campus, en [métodos de acceso](/es/administrators/accounts/#formas-de-unirse-y-de-entrar).

## Gestionar matrículas

Usa **Suspender** con una matrícula y **Activar** después: mientras está suspendida la persona no participa y pierde el rol, y no se borra nada. **Editar** cambia su inicio y su fin, y **Dar de baja** la quita. Quitar una matrícula nunca borra las calificaciones ni el progreso de la persona, y solo retira lo que esa matrícula dio: un rol dado a mano, o por otra matrícula, se queda.

## Cuándo entró cada persona por última vez

**Última visita** dice cuándo abrió cada persona el curso, o algo de él, por última vez. Si dice que no hay ninguna registrada desde una fecha, Kampus cuenta las visitas desde ese día y la persona no ha entrado desde entonces; lo anterior no se sabe. Los invitados no dejan visitas.

Lo ves si tienes `activities.visits.view`; los profesores lo tienen desde el principio, con o sin permiso de edición. En un curso con grupos separados ves solo a las personas de tus grupos, salvo que puedas ver todos. Los demás participantes nunca lo ven.

## Grupos

En **Grupos**, elige **Crear un grupo** y arrastra personas sobre él, o elige **Añadir personas** en el grupo: búscalas por su nombre, marca todas las que necesites y añádelas juntas. Un grupo con muchos miembros muestra los primeros, y **Mostrar** los demás. **Crear un conjunto de grupos** reúne varios para organizar una actividad, como los equipos de un proyecto. Solo las personas que participan en el curso pueden estar en sus grupos. [Tu curso](/es/teachers/your-course/#grupos) explica quién ve cada uno.

El menú de cada grupo y de cada conjunto, en su tarjeta, sirve para cambiarlo o eliminarlo:

- **Cambiar el grupo** le da otro nombre, dice para qué es y decide **Quién ve el grupo y a sus miembros**: todas las personas del curso, solo sus miembros, cada miembro sin ver a los demás, o solo quienes gestionan los grupos. Una actividad solo se hace en grupos con los que ven todos o sus miembros.
- **Eliminar el grupo** pregunta antes. Sus miembros siguen en el curso, con sus trabajos y sus calificaciones. Su conversación, sus eventos del calendario, su clave de acceso y sus excepciones se eliminan con él, y nadie cumplirá una [condición de acceso](/es/teachers/activities/#restringir-el-acceso) que pida ese grupo: cambia antes esas condiciones. Un grupo cuyos miembros hicieron trabajos juntos no se puede eliminar, para que nada de ello se pierda.
- **Eliminar el conjunto** deja sus grupos como están.

Mientras haya participantes en un curso publicado no puede volver a borrador.
