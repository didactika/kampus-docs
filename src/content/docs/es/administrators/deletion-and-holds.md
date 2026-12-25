---
title: Solicitudes de privacidad, retenciones y conservación
description: Responder a lo que las personas piden sobre sus datos personales, decidir sobre los borrados, establecer retenciones legales y fijar cuánto se conservan los datos.
sidebar:
  order: 7
---

Disponible desde la 0.1.0.

**Administración › General** tiene cuatro páginas en **Privacidad**: **Solicitudes**, [Políticas](/es/administrators/policies/), **Conservación** y **Retenciones legales**.

## Las solicitudes

**Solicitudes** muestra las copias y eliminaciones de datos personales que se han pedido, las más recientes primero. Fíltralas por **Tipo** (**Copia de los datos**, **Eliminación de la cuenta**) y por **Estado**. Las copias no necesitan nada de ti: Kampus las prepara y cada persona descarga la suya. Una eliminación pendiente de decisión dice antes de qué día hay que responderla.

**Solicitud para una persona** abre una copia o una eliminación para quien la ha pedido por otro medio, como una carta.

## Decidir sobre una eliminación

![La decisión sobre una eliminación, con el motivo de la persona, lo que se borra y el campo para el motivo del rechazo](../../../../assets/guides/es/deletion-request.png)

**Decidir** muestra el motivo que dio la persona, qué se borra y las retenciones legales que la dejarían en espera. Después:

- **Aprobar y borrar** borra los datos personales y cierra la cuenta. No se puede deshacer.
- **Rechazar** necesita que escribas el **Motivo del rechazo**. La persona lo lee en su cuenta.

## Quién decide

Una persona pide el borrado de sus datos y da un motivo. Quien tiene `privacy.request.approve` en el campus lo aprueba o lo rechaza; los administradores del campus y de la plataforma lo tienen desde el principio. Quien pide un borrado y puede aprobarlo no tiene que esperar.

Con `privacy.request.manage` puedes pedir el borrado de los datos de otra persona, por ejemplo cuando te lo pidió por escrito; dilo en el motivo, porque queda registrado junto con quién lo aprobó.

## Qué pasa cuando apruebas

Cada parte de Kampus borra lo que solo afecta a la persona. Se borran las notificaciones y los eventos personales del calendario. Las notas, el progreso y la prueba de qué políticas aceptó se conservan, porque pertenecen al expediente académico; apuntan a la cuenta, que queda como una lápida: sin usuario, correo ni contraseña, y con un nombre inventado. La persona no puede volver a entrar. Todo queda auditado: la petición, quién la aprobó y el borrado.

Rechazar una petición no cambia ningún dato, y la persona puede volver a pedirlo.

## Retenciones legales

**Establecer una retención** dice qué abarca, una persona o todo el campus, el motivo y, si quieres, **Hasta** cuándo dura; si se deja vacío, dura hasta que la levantes con **Levantar**. Necesitas `privacy.hold.manage`. La lista conserva las que ya acabaron, como **Terminada** o **Levantada**. Mientras una retención está activa, un borrado aprobado espera y aparece como retenido; sigue solo cuando levantas la retención o pasa su fecha. Las retenciones no impiden pedir ni aprobar: solo impiden el borrado.

## Cuánto tiempo se conservan los datos

Las notas, el progreso y la prueba de aceptación se conservan después de borrar una cuenta. **Conservación** muestra cada tipo de datos que el campus debe guardar. Con `privacy.retention.manage` escribes durante cuántos días y eliges **Guardar**; si se deja vacío, el dato se conserva sin límite. Cuando pasan esos días desde el borrado, un trabajo diario purga esos datos definitivamente, salvo que una retención legal cubra la cuenta: entonces espera a que esta termine. Cada purga queda auditada y no se repite.

## Quién abrió qué, y durante cuánto tiempo

Kampus conserva cuándo abrió cada persona cada curso y cada actividad, para que quien enseña sepa quién necesita ayuda. Es una línea por día, con la primera hora, la última y cuántas veces, y nada de lo que la persona leyó o hizo. Solo lo ven quienes tienen `activities.visits.view`, en sus propios cursos.

En **Administración › Cursos › Actividades**, **Conservar las visitas durante** dice cuántos días: un año desde el principio, y con 0 se conservan hasta que se borra la cuenta. Un trabajo diario borra las más antiguas; solo queda la última vez que cada persona entró en un curso, mientras siga participando en él. Las visitas van en la copia de sus datos que pide una persona, y al borrar la cuenta se borran todas a la vez. Si tu política de privacidad dice qué conserva el campus, dilo ahí.
