---
title: Ajustes y actividad del campus
description: Cambiar los ajustes del campus, leer su registro de actividad, seguir sus tareas en segundo plano y repetir lo que falló.
sidebar:
  order: 9
---

Disponible desde 0.1.0.

## Ajustes

Los ajustes del campus están en **Administración**, una página por cada parte de Kampus, en la pestaña de aquello de lo que trata: **Ajustes de cursos** en **Cursos**, **Ajustes de cuentas y acceso** en **Personas**, **Ajustes de notificaciones y mensajes** en **General**, los de cada plugin en **Plugins**. El buscador de la administración es el camino más corto: encuentra un ajuste por su nombre, su ayuda o su clave.

Los ajustes de un curso están en la pestaña **Ajustes** del curso, los de una categoría en la pestaña **Ajustes** de su página, y los de una forma de registrarse o de iniciar sesión, en **Personas › Métodos de acceso**.

Un ajuste se pone para el campus, una categoría, un curso o una sección, según permita cada uno. Un lugar toma el valor del más cercano por encima que lo ponga, salvo que uno lo **bloquee**; bloquear un valor en el campus impide que ningún curso lo cambie. La [referencia de ajustes](/reference/settings/) los enumera todos, con lo que aceptan y quién puede cambiarlos.

Lo que cambias espera en una barra al pie hasta que lo **guardas**. Cada ajuste dice si es heredado, si está bloqueado, sin guardar, o si necesita reiniciar el servidor. Su menú tiene:

| | |
| --- | --- |
| **Bloquear para los niveles inferiores** | Impide que las categorías y los cursos lo cambien |
| **Volver a heredar el valor** | Quita el tuyo |
| **Historial de cambios** | Quién lo cambió, cuándo, y de qué a qué |

Si puedes ajustar toda la plataforma, elige el nivel en la cabecera de la página. El operador también puede cambiarlos con [órdenes](/operators/#settings).

## Registro de actividad

**Administración › Informes › Registro de actividad** cuenta lo que ha ocurrido en el campus: quién hizo qué, cuándo y dónde, como dar un rol, quitar una matrícula, sobrescribir una calificación o archivar un curso. Una categoría tiene el suyo en la pestaña **Actividad** de su página, y un curso en **Más › Registro de actividad**.

![El registro de actividad de lo que hizo una persona, con sus filtros y, en cada anotación, quién lo hizo, a quién y qué rol se dio](../../../../assets/guides/es/activity-log.png)

Fíltralo por la persona que lo hizo o a la que se refiere, por lo que ocurrió y por fechas. Los filtros quedan en la dirección de la página, así que puedes enviarla a un compañero que pueda leer lo mismo.

Quien tiene `events.audit.view` lee el registro de los lugares que gestiona; lo que ocurrió en otros se omite. Nadie puede cambiar una anotación, y se conservan dos años.

## Tareas en segundo plano

El trabajo que no ocurre mientras alguien espera, como enviar mensajes, preparar archivos o recalcular calificaciones, se hace aparte de las páginas. **Administración › Sistema › Tareas en segundo plano** lo muestra, lo más reciente primero, con el estado de cada tarea y todos sus intentos.

- **Repetir** vuelve a hacer una tarea que falló.
- **Cancelar** evita que se haga una tarea en espera. Una en curso se detiene en su siguiente paso, y lo que ya hizo se conserva.

**Tareas programadas** enumera lo que se repite, como eliminar las cuentas cuyo plazo para volver ha terminado. Cada una dice cuándo se hace la próxima vez. Puedes:

- **Cambiar** cuándo se hace: cada pocos minutos, cada hora, todos los días, todas las semanas o con una regla propia, y en qué zona horaria;
- desactivarla: hasta que se active de nuevo, o se haga a mano, nadie hace ese trabajo;
- **Realizar ahora**, sin cambiar cuándo se repite.

![Las tareas que se repiten, con cada cuánto se hacen, cuándo se hicieron por última vez y cuándo será la próxima](../../../../assets/guides/es/schedules.png)

Estas tareas son de toda la instalación, así que solo abre estas páginas quien administra todos los campus, con `tasks.job.manage`. La [referencia de trabajos](/reference/jobs/) enumera todas las tareas, y el operador tiene lo mismo con [órdenes](/operators/#background-jobs).

## Lo que no se pudo realizar

Cuando ocurre algo en el campus, otras partes de Kampus reaccionan: avisan, calculan o ponen al día otros datos. Una reacción que falla se reintenta con una espera cada vez mayor y, tras ocho intentos, te espera en **Administración › Sistema › Lo que no se pudo realizar**. Lo demás sigue mientras tanto.

Corrige primero lo que la hizo fallar, como un servidor de correo que no respondía, y pulsa después **Volver a intentarlo** en una de ellas o **Volver a intentar todas**. El detalle técnico de cada una está ahí para quien tenga que buscar la causa.

Necesita `events.delivery.manage` en todos los campus. La primera pestaña de la administración te avisa cuando falla una tarea o una reacción. Mira también [los eventos y el registro de auditoría](/operators/#events-and-the-audit-log) para el operador.
