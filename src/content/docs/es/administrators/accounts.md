---
title: Cuentas
description: Invitar a personas, el ciclo de vida de una cuenta, el borrado con periodo de gracia, las cuentas de servicio, y las formas de unirse y de entrar.
sidebar:
  order: 2
---

Disponible desde 0.1.0.

**Administración › Personas › Cuentas** enumera a las personas del campus. Encuéntralas por su nombre, usuario o correo, con las palabras en cualquier orden y con o sin tildes, o por su estado, y abre una para verla entera. Con varias elegidas, cambias su estado, les das un rol o las añades a un grupo a la vez.

![La lista de cuentas, con la búsqueda, los filtros por estado y tipo, y los botones para invitar y crear una cuenta](../../../../assets/guides/es/accounts.png)

- **Invitar a una persona** envía un correo con un enlace para elegir la contraseña.
- **Crear cuenta** crea una que está activa al momento, con la contraseña que elijas.
- El menú de al lado tiene **Invitar a varias personas**, desde una lista o un archivo, y **Crear una cuenta de servicio**.

La página de una cuenta tiene estas pestañas:

| Pestaña | Qué tiene |
| --- | --- |
| **Perfil** | El nombre, cómo se muestra, el idioma, la zona horaria y la foto |
| **Roles** | Los roles que tiene, y dónde. **Asignar un rol en el campus** da uno que cuenta en todas las categorías y cursos |
| **Seguridad** | Sus segundos factores, para [quitárselos](#quitar-los-segundos-factores) cuando los ha perdido, y dónde tiene la sesión iniciada, para cerrar alguna |
| **Identificadores externos** | Los identificadores que otros sistemas dan a la persona |
| **Tokens** | Los tokens de API de la cuenta, para emitirlos y revocarlos |

Una cuenta pertenece a un campus. Su nombre de usuario y su correo son únicos en el campus, y las mayúsculas no cuentan: `Ana@Example.org` y `ana@example.org` son la misma cuenta.

## Estados

| Estado | Significado |
| --- | --- |
| Invitada | Un gestor invitó a la persona; el enlace de invitación le permite elegir su contraseña |
| Pendiente de confirmar | La persona se registró; el enlace enviado a su correo confirma la cuenta |
| Activa | La persona puede iniciar sesión |
| Suspendida | La persona no puede iniciar sesión; todas sus sesiones y tokens de API terminaron a la vez |
| Pendiente de eliminar | La persona no puede iniciar sesión, y la cuenta se elimina al terminar el periodo de gracia. Aún se puede conservar |
| Eliminada | Sus datos personales se borraron; solo queda un seudónimo, para que los registros sigan apuntando a ella |

Cada cambio de estado guarda quién lo hizo, cuándo y por qué. No puedes cambiar el estado de tu propia cuenta.

## Invitar a personas

Con `identity.account.invite` invitas a una persona por correo y, si quieres, con un nombre de usuario (si no, se usa el correo). Recibe un enlace válido 7 días para elegir su contraseña; el enlace funciona una sola vez. Si caducó o se perdió, abre la cuenta y elige **Reenviar la invitación**. Kampus nunca crea, envía ni muestra una contraseña.

Cuando el campus permite el registro libre, los visitantes crean su propia cuenta desde la página de inicio de sesión; la confirman con el enlace enviado a su correo, válido 24 horas.

## Quitar los segundos factores

Quien cambia de móvil y ha perdido sus códigos de recuperación ya no puede terminar de iniciar sesión. Con `identity.second_factor.reset`, que tienen los administradores y los gestores:

1. Comprueba que es la persona quien lo pide, por otro medio que no sea un correo que acabas de recibir: quien conozca su contraseña podría pedirlo en su nombre.
2. Abre su cuenta y elige **Seguridad**.
3. Pulsa **Eliminar los segundos factores** y confirma. Si iniciaste sesión hace más de 15 minutos, antes escribes tu contraseña.

Se quitan todos sus segundos factores y códigos de recuperación, y terminan todas sus sesiones. Kampus avisa a la persona por correo y lo escribe en el registro de auditoría. La persona inicia sesión con su contraseña y vuelve a configurar un segundo factor si el campus o uno de sus roles lo exige.

No puedes hacerlo con quien tiene permisos que tú no tienes, ni contigo: los tuyos están en [tu cuenta](/es/learners/your-account/#segundos-factores).

## Formas de unirse y de entrar

**Administración › Personas › Métodos de acceso** muestra las formas de unirse al campus y de entrar en él. Abre una para configurarla:

| Método | Qué hace |
| --- | --- |
| **Registro por correo** | Permite a los visitantes crear su propia cuenta. Está desactivado hasta que lo actives |
| **Invitación** | Siempre disponible: tú invitas, y el enlace de la invitación funciona los días que fijes |
| **Proveedores de identidad** | Las personas entran con la cuenta de su institución. Mira [más abajo](#proveedores-de-identidad) |
| **Invitados** | Lo que puede ver quien no ha iniciado sesión: los permisos del rol Invitado |

Si el campus tiene [políticas](/es/administrators/policies/), quien se registra las acepta antes.

## Suspender y reactivar

Con `identity.account.suspend` suspendes una cuenta indicando un motivo, y la reactivas después. Mientras está suspendida, la persona no puede iniciar sesión y pierde todos sus permisos. Si dos administradores cambian la misma cuenta a la vez, el segundo cambio se rechaza en lugar de sobrescribir el primero.

## Borrar

Con `identity.account.delete` programas un borrado. La cuenta se suspende en el acto y se borra al terminar el periodo de gracia (14 días por defecto). Hasta entonces **Conservar la cuenta** cancela el borrado, y reactivar la cuenta también lo cancela. Cuando es la persona quien pide el borrado de sus datos, lo decides en [Privacidad](/es/administrators/deletion-and-holds/).

Cuando se ejecuta el borrado, se eliminan los datos personales de la cuenta: correo, nombre de usuario, contraseña, segundos factores, sesiones, tokens de API y el registro de inicios de sesión. La cuenta queda como lápida con un seudónimo como `deleted-3f9a1c2b7e0d`, para que las calificaciones y aportaciones conserven una referencia válida. El correo queda libre para una cuenta nueva.

## Perfiles de las personas

Con `users.profile.update_any` cambias el perfil de cualquier persona de tu campus: su nombre, cómo se muestra, su idioma y su zona horaria. El cambio se compara con la versión que leíste, así que nunca sobrescribe otro hecho entretanto, y la persona ve los valores nuevos al momento.

## Cuentas de servicio

Una cuenta de servicio es para una integración, no para una persona. No tiene contraseña ni puede iniciar sesión: actúa solo con tokens de API y solo tiene los roles que le asignes. Se crea con `identity.account.invite`; sus tokens se emiten y revocan en la pestaña **Tokens** de su página, con `identity.token.manage_any`. Un token se muestra una sola vez, al emitirlo.

## Proveedores de identidad

Con `identity.provider.manage` conectas un proveedor OpenID Connect (por ejemplo, el inicio de sesión único de tu organización) al campus. En **Métodos de acceso › Proveedores de identidad**, **Añadir un proveedor** pide:

| Campo | Qué escribir |
| --- | --- |
| **Nombre** | Lo que dice el botón: «Continuar con» y este nombre |
| **Emisor** | La dirección del proveedor, como `https://login.example.org` |
| **ID de cliente** y **Secreto del cliente** | Los que te dio el proveedor. El secreto se guarda cifrado y no se vuelve a mostrar |
| **Vinculación con las cuentas** | Cómo se crea el primer vínculo; mira más abajo |

La página de inicio de sesión muestra entonces su botón, y quien ya tiene cuenta puede vincular el proveedor en **Mi cuenta › Acceso**.

La cuenta de una persona en el proveedor se vincula una vez a su cuenta de Kampus, mediante el identificador que el propio proveedor le da, y desde entonces se usa ese vínculo. **Vinculación con las cuentas** decide cómo se crea el primer vínculo:

| Opción | Primer inicio de sesión con el proveedor |
| --- | --- |
| Solo la cuenta ya vinculada al proveedor | No se vincula nada al iniciar sesión: solo valen los vínculos creados antes |
| La cuenta con el mismo correo verificado | Vincula con la cuenta activa del mismo correo, solo si el proveedor indica que el correo está verificado |
| Pedir a la persona que confirme la cuenta | La persona lo confirma iniciando sesión con su contraseña de Kampus; entonces se crea el vínculo |

Kampus nunca vincula una cuenta solo porque coincida un correo sin verificar. Iniciar sesión con un proveedor pide el segundo factor como cualquier otro inicio de sesión, y las cuentas suspendidas tampoco pueden entrar con un proveedor.

## Grupos del sistema

**Administración › Personas › Grupos del sistema** reúne a personas del campus o de una categoría, para matriculaciones e informes. Con `users.system_group.manage` creas uno con un código y un nombre, y sus miembros llegan por tres vías:

| Origen | Cómo |
| --- | --- |
| A mano | Tú añades y quitas personas |
| Por regla | El grupo compara un campo del perfil (nombre, apellidos, idioma, zona horaria) con un valor; aplicar la regla añade a quien coincide y quita a quien ya no |
| Por sincronización | Otra parte de Kampus, o una integración, mantiene la lista |

Cada origen quita solo lo que añadió: quitar a alguien que añadiste a mano lo deja en el grupo si la regla también lo incluye, y aplicar la regla nunca quita a quien añadiste tú.

## Permisos de identidad

| Permiso | Qué permite | Roles por defecto |
| --- | --- | --- |
| `identity.account.invite` | Invitar a personas y crear cuentas de servicio | Administradores, Gestor |
| `identity.account.suspend` | Suspender y reactivar cuentas | Administradores, Gestor |
| `identity.account.delete` | Programar y cancelar borrados | Administradores |
| `identity.account.read` | Consultar las cuentas del campus | Administradores, Gestor |
| `identity.provider.manage` | Configurar proveedores de identidad | Administradores |
| `identity.token.manage_own` | Crear y revocar los propios tokens de API | Administradores, Gestor, Usuario autenticado |
| `identity.token.manage_any` | Crear y revocar los tokens de cualquier cuenta | Administradores |
| `users.profile.update_own` | Editar el propio perfil y preferencias | Todos |
| `users.profile.update_any` | Editar el perfil y las preferencias de cualquiera | Administradores, Gestor |
| `users.system_group.manage` | Crear grupos del sistema y gestionar sus miembros | Administradores, Gestor |
| `identity.policy.manage` | Cambiar la política de identidad de la plataforma o de un campus | Administradores |

Toda persona activa tiene el rol **Usuario autenticado** en su campus.

## Política por defecto

| Ajuste | Por defecto |
| --- | --- |
| Registro libre | Desactivado |
| Contraseña más corta | 12 caracteres, sin contener el nombre de usuario ni el correo |
| Enlace de confirmación | 24 horas |
| Enlace de invitación | 7 días |
| Sesión | Termina tras 8 horas sin uso, y a los 7 días como máximo |
| Operaciones sensibles | Piden la contraseña de nuevo si el último inicio de sesión tiene más de 15 minutos |
| Tokens de API | 90 días por defecto, un año como máximo |
| Periodo de gracia del borrado | 14 días |
| Inicios de sesión fallidos | Tras 3, cada nuevo intento espera más; tras 10, el inicio de sesión se bloquea 15 minutos |

Cada fila es un ajuste (`identity.self_sign_up`, `identity.password_min_length`, `identity.confirmation_hours`, `identity.invitation_days`, `identity.session_idle_hours`, `identity.session_lifetime_days`, `identity.step_up_minutes`, `identity.token_default_days`, `identity.token_max_days`, `identity.deletion_grace_days`, `identity.throttle_slow_after`, `identity.throttle_lock_after`, `identity.throttle_lock_minutes` y otros) que cambias para toda la plataforma o para un campus con `identity.policy.manage`, que tienen los administradores. Un valor fijado para la plataforma y bloqueado vale para todos los campus.
