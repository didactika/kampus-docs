---
title: Ajustes y actividad del campus
description: Cambiar los ajustes del campus, seguir sus tareas en segundo plano y sus entregas, y leer su registro de auditoría.
sidebar:
  order: 9
---

Disponible desde 0.1.0.

## Ajustes

En **Administración › Ajustes** hay una página por cada parte de Kampus, en grupos. El buscador de la administración encuentra un ajuste por su nombre, su ayuda o su clave. Los de una categoría o un curso están en la pestaña **Ajustes** de su página, en **Cursos**, y los de una forma de entrar o de acceder, en **Personas › Métodos de acceso**.

Un ajuste se pone para el campus, una categoría, un curso o una sección, según permita cada uno. Un lugar toma el valor del más cercano por encima que lo ponga, salvo que uno lo **bloquee**; bloquear un valor en el campus impide que ningún curso lo cambie. La [referencia de ajustes](/reference/settings/) los enumera todos, con lo que aceptan y quién puede cambiarlos.

Lo que cambias espera en una barra al pie hasta que lo **guardas**. Cada ajuste dice si es heredado, si está bloqueado, sin guardar, o si necesita reiniciar el servidor. Su menú tiene:

| | |
| --- | --- |
| **Bloquear para los niveles inferiores** | Impide que las categorías y los cursos lo cambien |
| **Volver a heredar el valor** | Quita el tuyo |
| **Historial de cambios** | Quién lo cambió, cuándo, y de qué a qué |

Si puedes ajustar toda la plataforma, elige el nivel en la cabecera de la página. El operador también puede cambiarlos con [órdenes](/operators/#settings).

## Tareas en segundo plano

El trabajo que no ocurre mientras alguien espera, como eliminar las cuentas cuyo plazo de gracia terminó o mantener al día las matrículas de los grupos del sistema, se hace en **tareas**. Las programadas se ejecutan solas; se pueden ver las últimas y su estado, repetir una que falló y cambiar cuándo se ejecutan (consulta la [guía del operador](/operators/#background-jobs) y la [referencia de tareas](/reference/jobs/)).

## Entregas

Las partes de Kampus se cuentan lo que ha cambiado mediante eventos. Una entrega que falla se repite con una espera cada vez mayor y, tras ocho intentos, queda **muerta** a la espera de que alguien la revise; las siguientes continúan. Cuando hayas arreglado lo que la hacía fallar, vuelve a ejecutarla (consulta la [guía del operador](/operators/#events-and-the-audit-log)).

## Registro de auditoría

Los cambios importantes, como dar un rol, quitar una matrícula, sobrescribir una calificación o archivar un curso, se escriben en el registro de auditoría con quién los hizo, cuándo y qué cambió. Nadie puede cambiar una anotación, y se conservan dos años. Los gestores leen las de los lugares que gestionan.
