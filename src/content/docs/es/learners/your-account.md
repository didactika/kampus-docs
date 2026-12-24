---
title: Tu cuenta
description: Registrarte, iniciar sesión y todo lo que guarda Mi cuenta - tu perfil, tu contraseña, los segundos factores, las sesiones, tu correo, las cuentas vinculadas y los tokens de API.
sidebar:
  order: 7
---

Disponible desde 0.1.0.

## Obtener una cuenta

Tu campus te invita o te deja registrarte con tu correo. Cuando te deja registrarte, la página de inicio de sesión pregunta **¿Es su primera vez?** y ofrece **Crear una cuenta**: escribe tu correo, acepta las políticas del campus si las tiene y elige **Crear la cuenta**.

En los dos casos recibes un enlace por correo: ábrelo y elige tu contraseña. Un enlace de invitación dura 7 días y uno de registro 24 horas; cada uno funciona una sola vez. Si un enlace de registro caducó, regístrate otra vez; si era una invitación, pide a tu campus que te la reenvíe.

La página responde lo mismo tenga o no cuenta ese correo, para que nadie pueda averiguar quién la tiene. Si el tuyo ya la tenía, el mensaje que recibes te lo dice.

## Tu contraseña

Tu campus fija las reglas; por defecto una contraseña tiene al menos 12 caracteres y no puede contener tu nombre de usuario ni tu correo. Una contraseña nunca contiene espacios. Varias palabras que recuerdes, unidas por guiones u otros signos, forman una buena contraseña. El formulario te avisa mientras escribes si la contraseña tiene un espacio o si las dos copias no coinciden. Nadie en tu campus puede verla, y Kampus nunca te la envía.

## Iniciar sesión

![La página de inicio de sesión del campus, con un campo para el usuario o el correo y otro para la contraseña](../../../../assets/guides/es/sign-in.png)

Inicia sesión con tu nombre de usuario o tu correo y tu contraseña. Cuando no puedes entrar, Kampus no dice si la cuenta existe o si la contraseña era incorrecta, a propósito. Tras unos pocos intentos fallidos tienes que esperar un poco antes de volver a intentarlo, y tras muchos el inicio de sesión se bloquea un rato.

## Iniciar sesión con tu organización

Si tu campus conecta un proveedor, como el inicio de sesión único de tu organización, la página de inicio de sesión muestra un botón para él: **Continuar con** y su nombre. La primera vez, tu campus puede pedirte que lo confirmes iniciando sesión con tu contraseña de Kampus; después recibes un correo que avisa de que se vinculó el proveedor. El segundo factor se sigue pidiendo.

Si ya tienes cuenta, también puedes vincular tú el proveedor, en [Cuentas vinculadas](#cuentas-vinculadas).

## Las políticas del campus

Si tu campus ha publicado políticas que aún no has aceptado, o una versión nueva de alguna, las ves en cuanto inicias sesión. Lee cada una y elige **Aceptar** para seguir, o **Cerrar sesión**. Puedes volver a leerlas cuando quieras en [tus datos](/es/learners/your-data/#políticas-que-aceptas).

## Mi cuenta

Abre tu menú, al final de la barra, y elige **Mi cuenta**. Tiene cuatro pestañas:

| Pestaña | Qué guarda |
| --- | --- |
| **Perfil** | Tu nombre, tu imagen, tu idioma y tu zona horaria |
| **Seguridad** | Tu contraseña, la verificación en dos pasos y tus sesiones abiertas |
| **Acceso** | Tu correo, las cuentas de otros servicios con las que entras y tus tokens de API |
| **Privacidad** | Una copia de tus datos, la eliminación de tu cuenta y las políticas que aceptaste. Mira [Tus datos](/es/learners/your-data/) |

## Tu perfil

Tu perfil guarda tu nombre y apellidos, cómo se te muestra, tu idioma y tu zona horaria. Lo cambias tú; los administradores de tu campus también pueden cambiarlo. Si alguien lo cambió mientras lo editabas, Kampus te pide recargar en lugar de sobrescribir su cambio.

Tus preferencias, como cada cuánto recibes resúmenes, pertenecen a las partes de Kampus que las ofrecen; cada una tiene un valor por defecto hasta que eliges.

## Idioma y ayuda

Kampus habla el idioma de tu perfil; hasta que eliges uno, usa el de tu navegador si el campus lo ofrece. Un curso que se imparte en un idioma muestra sus páginas en ese; lo que las rodea sigue en el tuyo. Las fechas y los números siguen tu idioma y tu zona horaria. En cada pantalla, el icono de ayuda de la barra abre la guía que la explica, si tu campus enlaza su manual.

## Cambiar tu correo

![La pestaña Acceso de la cuenta, con el correo y los tokens de API](../../../../assets/guides/es/account-access.png)

1. En **Acceso**, elige **Cambiar el correo**.
2. Escribe el **Nuevo correo** y elige **Enviar el enlace**. Si iniciaste sesión hace más de 15 minutos, Kampus te pide antes tu contraseña.
3. Abre el enlace que llega a la dirección nueva.

La dirección nueva solo se usa cuando abres el enlace; hasta entonces la página dice que está pendiente de confirmar. Kampus avisa también del cambio a la dirección actual. Si inicias sesión con tu correo, desde entonces lo haces con el nuevo.

## Cuentas vinculadas

Si tu campus conecta un proveedor, **Acceso** tiene también **Cuentas vinculadas**: las cuentas de otros servicios con las que puedes entrar, y cuándo se usó cada una por última vez.

- **Vincular una cuenta de** el proveedor te lleva a él. Inicia sesión allí; al volver, elige **Vincular la cuenta**.
- **Desvincular** hace que ya no puedas entrar con esa cuenta. Si es tu única forma de iniciar sesión, Kampus te pide que establezcas antes una contraseña.

Una cuenta de un proveedor solo puede estar vinculada a una persona del campus.

## Tokens de API

Un token deja que una aplicación actúe en tu nombre, por ejemplo un horario que lee tu calendario. En **Acceso**, **Emitir un token** pide un nombre que te recuerde para qué es, los permisos que lleva y el día en que caduca, 90 días después si no eliges otro. Un token nunca hace más de lo que puedes hacer tú.

El token se muestra una sola vez, al emitirlo: usa **Copiar**, guárdalo donde la aplicación lo necesite y elige **Hecho**. Nadie puede volver a mostrarlo. La lista te dice cuándo se usó cada uno; usa **Revocar** con los que ya no se utilicen y con cualquiera que creas que ha visto otra persona.

Solo ves esto si tu campus te deja emitir tokens.

## Sesiones

Cada navegador o aplicación con la que inicias sesión tiene su propia sesión. Una sesión termina tras 8 horas sin uso, a los 7 días como máximo, o cuando cierras sesión. **Sesiones abiertas**, en **Seguridad**, muestra las tuyas; **Cerrar la sesión** termina una que no reconozcas.

## Cambiar tu contraseña

En **Seguridad**, para **Cambiar la contraseña** necesitas la actual y, si iniciaste sesión hace más de 15 minutos, confirmarla primero. Al cambiarla terminan todas tus sesiones y tokens de API, en todos tus dispositivos, y recibes un correo que te lo avisa.

## Segundos factores

Un segundo factor protege tu cuenta aunque alguien conozca tu contraseña. En **Seguridad**, **Verificación en dos pasos** te deja añadir:

- una aplicación de autenticación, con **Añadir aplicación de autenticación**: escanea el código QR con la aplicación y escribe el código de seis cifras que muestra;
- códigos por correo, con **Añadir códigos por correo**: al iniciar sesión, Kampus envía a tu correo un código de ocho cifras, válido 10 minutos.

Al añadir tu primer factor recibes diez códigos de recuperación. Solo se muestran una vez: guárdalos en un lugar seguro. Cada uno sirve una sola vez en lugar de tu segundo factor, por ejemplo si pierdes el móvil. **Nuevos códigos de recuperación** crea otro juego cuando quieras, que sustituye al anterior. Si no tienes ni tu factor ni un código, pídeselo a tu campus: quien gestiona las cuentas puede quitar tus segundos factores, y recibes un correo cuando lo hace.

Cuando tienes un segundo factor, cada inicio de sesión lo pide. Cada inicio de sesión acepta un solo intento: tras un código equivocado vuelves a escribir tu contraseña. Si tu campus o uno de tus roles exige un segundo factor y aún no tienes ninguno, lo configuras al iniciar sesión: escanea el código con una aplicación de autenticación, o escribe su clave en ella, introduce el código que muestra y guarda tus códigos de recuperación antes de continuar. Añadir o quitar un factor pide tu contraseña de nuevo si iniciaste sesión hace más de 15 minutos, y cada vez recibes un correo.

## Recuperar el acceso

Si olvidas tu contraseña, elige **¿Ha olvidado su contraseña?** en la página de inicio de sesión y pide un enlace de recuperación con tu correo; dura 30 minutos. Si tu cuenta tiene un segundo factor, debes dar un código de tu aplicación o un código de recuperación antes de elegir la contraseña nueva; un código por correo no vale, porque el enlace ya llegó por correo. Recuperar el acceso termina todas tus sesiones y tokens de API, y vuelves a iniciar sesión con la contraseña nueva. Puedes pedir como máximo tres enlaces por hora.
