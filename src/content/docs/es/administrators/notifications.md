---
title: Notificaciones
description: Qué reciben por correo y push las personas de tu campus, los textos que leen y qué pueden cambiar.
sidebar:
  order: 8
---

Disponible desde la 0.1.0.

Todo lo de esta página está en **Administración › General › Notificaciones**, salvo quién puede escribir a quién, que está en los ajustes **Notificaciones y mensajes**, en el mismo grupo.

## Canales

Cada tipo de notificación puede llegar a la bandeja de las personas, por correo y como notificación push en los navegadores y móviles que permitan. Cada tipo viene con los canales que eligió su módulo, y cada persona los cambia canal por canal. Los tipos obligatorios siempre llegan a la bandeja.

## Valores por defecto del campus

**Qué reciben las personas** es una tabla con una fila por tipo y una columna por canal, donde se activa o se desactiva cada uno; el candado de al lado impide que las personas lo cambien.

Con `notify.defaults.manage` fijas lo que da el campus para un tipo en un canal, por ejemplo las notas por correo. Quien no eligió otra cosa recibe tu valor. Cuando bloqueas un valor, se aplica a todo el mundo y nadie puede cambiarlo: así haces obligatorio un canal o lo prohíbes.

## Textos

En **Textos de las notificaciones** eliges un tipo, un canal y un idioma, y escribes el asunto y el texto. La página dice si lo que se envía es **Escrito por el campus** o **Predeterminado**. **Guardar el texto** envía el tuyo desde entonces, y **Volver al texto predeterminado** lo elimina.

Con `notify.template.manage` escribes el asunto y el texto del correo y del push de cada tipo e idioma. Escribe `{{summary}}` para la descripción del tipo y el nombre de un campo de la notificación, como `{{course}}`, para su valor. Cada persona recibe el texto en su idioma, o en inglés si no hay en el suyo, y la descripción del tipo si no hay ningún texto.

## Cómo se ve un correo

![La vista previa de un correo, con el color y el nombre del campus en la cabecera y un botón para abrir el campus](../../../../assets/guides/es/mail-preview.png)

**Vista previa** muestra el correo como lo reciben las personas, con lo que has escrito, incluso antes de guardarlo. Todos los correos del campus llevan su marca: los colores de su tema, y su logotipo o su nombre en la cabecera. Los cambias en **Apariencia › Tema**; mira [el tema](/es/administrators/customisation/#tema).

## Mensajes

Dos ajustes del campus deciden cómo se escriben las personas entre sí. Los dos necesitan `notify.defaults.manage`.

| Ajuste | Valores | Por defecto |
| --- | --- | --- |
| `notify.messaging` | `course`: quienes participan juntos en un curso; `campus`: cualquiera del campus; `nobody`: nadie | `course` |
| `notify.message_retention_days` | Días que se guarda un mensaje antes de eliminarlo, de 0 a 3650; con 0 se guardan hasta que todas las personas de la conversación los borran | `0` |

Quien tiene `notify.message.anyone` escribe a cualquiera del campus, diga lo que diga `notify.messaging`. Los roles de administración lo tienen. Cada noche Kampus elimina los mensajes que todos han borrado y los que superan lo que guarda el campus.

## Envío

El correo y el push salen unos instantes después de lo que los causó, nunca mientras espera quien lo causó. Si falla el envío, Kampus vuelve a intentarlo más tarde, esperando cada vez más, y lo deja tras cinco intentos. A quien no tiene dirección de correo, o ningún navegador o móvil permitido, se le salta en ese canal. Hasta que la operación configure cómo se envían el correo y el push, el servidor los escribe en su registro.
