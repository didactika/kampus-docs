---
title: Roles y permisos
description: Los roles por defecto de un campus, qué puede hacer cada uno y cómo funcionan las anulaciones, la congelación y "ver como".
sidebar:
  order: 2
---

Disponible desde 0.1.0.

**Administración › Personas › Roles y permisos** es una tabla con todos los permisos y lo que cada rol le da a cada uno. Abre un rol para ver quién lo tiene y para cambiarlo. **Comprobar acceso** dice si una persona puede hacer algo, y por qué.

Todo lo que una persona puede hacer en Kampus depende de los roles que tiene y de dónde los tiene. Un rol se tiene en un **ámbito**: la plataforma, un campus, una categoría, un curso, una sección o una actividad. Un rol en un ámbito vale ahí y en todo lo que cuelga de él.

## Roles por defecto

Cada campus nuevo recibe estos roles, cada uno creado a partir de la plantilla del mismo nombre. Puedes cambiar cualquiera y devolverlo a su plantilla cuando quieras; antes de restablecerlo, Kampus muestra en qué difiere.

| Rol | Permisos de acceso por defecto |
| --- | --- |
| Administrador de la plataforma | Todos |
| Administrador del campus | Todos |
| Gestor | Asignar y quitar roles, cambiar anulaciones (no las de riesgo), ver como, revisar |
| Creador de cursos | Ninguno de los permisos de acceso |
| Profesor | Asignar roles, ver como, revisar |
| Profesor sin edición | Revisar |
| Responsable de sección | Asignar roles, revisar |
| Estudiante, Mentor, Usuario autenticado | Ninguno de los permisos de acceso |
| Invitado | Ninguno, y nunca un permiso de escritura o de riesgo |

Los visitantes sin sesión leen con el rol **Invitado** del campus.

Cuando se instala una parte nueva de Kampus en un sitio en marcha, los roles que ya existen reciben sus permisos con los valores que les da su plantilla; los valores que cambiaste se quedan como están.

## Crear y cambiar un rol

Con `access.role.manage` creas los roles que necesita tu campus. En **Administración › Personas › Roles y permisos**, pulsa **Crear un rol** y elige:

- **Nombre**: lo que leen las personas, igual en todos los idiomas. Los roles por defecto se traducen al idioma de cada lector mientras no les pongas un nombre propio.
- **Basado en**: el rol cuya plantilla da sus permisos al nuevo. Quien puede dar ese rol puede dar también el nuevo.
- **Se asigna en**: los lugares donde se puede dar el rol a una persona, como las categorías o los cursos.

Se abre la página del rol nuevo. Ahí cambias sus permisos y, en **Uso del rol**, su nombre, dónde se asigna y qué roles puede asignar, cambiar o adoptar para ver un lugar. Lo que cambias espera en una barra al pie hasta que lo guardas, todo a la vez. Si otra persona guardó el mismo rol entretanto, Kampus te lo muestra como está ahora, así que ninguna de las dos pisa lo de la otra.

![La página del rol de profesor, con su nombre, dónde se asigna y los roles que puede asignar](../../../../assets/guides/es/role.png)

**Comparar con su plantilla** enumera los permisos que difieren, con el valor de cada lado. **Usar los valores de la plantilla** da al rol esos valores; su nombre, sus lugares y los roles con los que puede tratar se quedan como están.

**Eliminar el rol** se ofrece en los roles que creaste. No se puede eliminar un rol que alguien tiene, o que un curso usa para matricular a personas o para aprobarlas: retíralo antes, o cámbialo en el curso. Los roles por defecto no se pueden eliminar.

## Dar un rol durante un tiempo

La pestaña **Roles** dice a quién se dio un rol en un lugar. La de una categoría está en su página, en **Administración › Cursos**; la de un curso está en el curso, en **Más › Roles y permisos**. Pulsa **Asignar un rol aquí**, elige la persona y el rol y, si quieres, **Desde** y **Hasta**: el rol solo vale entre esos días y termina solo. Para cambiar el periodo de un rol que alguien ya tiene, asígnalo de nuevo con el periodo nuevo.

Un rol que viene de una matrícula o de un grupo también aparece ahí, y se retira desde donde vino.

## Los permisos de acceso

| Permiso | Qué permite | Ámbito más bajo |
| --- | --- | --- |
| `access.grant.create` | Dar un rol a una persona | Sección |
| `access.grant.delete` | Quitar un rol a una persona | Sección |
| `access.override.update` | Cambiar el valor de un rol en un ámbito | Actividad |
| `access.override.risky` | Cambiar un permiso de riesgo en un ámbito | Actividad |
| `access.role.manage` | Crear, cambiar y restablecer roles | Campus |
| `access.scope.freeze` | Congelar y descongelar un ámbito | Actividad |
| `access.view_as` | Ver un ámbito como otro rol | Actividad |
| `access.review` | Consultar quién tiene qué roles y por qué se decide una comprobación | Actividad |

Las demás partes de Kampus declaran sus propios permisos; aparecerán aquí a medida que estén disponibles.

## Cómo se decide una comprobación

1. Cuentan los roles que la persona tiene en el ámbito y en sus antecesores, mientras la asignación esté vigente.
2. Para cada rol, el valor es la **anulación** más cercana desde el ámbito hasta el campus; si no hay ninguna, vale el valor propio del rol.
3. Cualquier **prohibir** rechaza. Si no, basta un **permitir**.

Toda decisión se puede explicar: Kampus muestra los roles considerados, el valor de cada uno y el ámbito del que viene.

## Roles asignables

Un rol solo puede dar, anular o "ver como" los roles que tiene **permitidos**. Por ejemplo, un profesor puede dar el rol de estudiante, pero no el de gestor. Esto se configura en cada rol.

## Reglas de seguridad

- Un campus siempre conserva al menos una persona que puede gestionarlo: Kampus rechaza un cambio que lo dejaría sin ninguna.
- En un ámbito **congelado** no se puede cambiar nada, solo leer.
- Las cuentas suspendidas pierden todos sus permisos hasta que se restauran.
- Cada cambio de un rol, una asignación o una anulación queda registrado con quién lo hizo y cuándo.

## Exigir un segundo factor

Con `access.role.manage` puedes hacer que un rol exija un segundo factor. Quien tenga ese rol debe darlo en cada inicio de sesión, y quien no tenga ningún factor configura una aplicación de autenticación en su siguiente inicio de sesión: avisa para que la tengan a mano. No puede quitar su último factor mientras tenga el rol. El campus también puede exigir un segundo factor a todo el mundo.

## Ver como

Con `access.view_as`, que tienen los administradores, los gestores y los profesores, ves una categoría o un curso tal y como los ve otro rol, por ejemplo como estudiante. Solo puedes elegir los roles que el tuyo tiene [permitidos](#roles-asignables).

- Para ver una categoría, ábrela en **Administración › Cursos** y pulsa **Ver como**.
- Para ver un curso, ábrelo y elige **Más › Ver como**, o elige **Ver el curso con el rol de** alguien en sus participantes. Consulta [ver como estudiante](/es/teachers/people-and-rules/#ver-como-estudiante).

Elige el rol y pulsa **Ver**. Si iniciaste sesión hace más de 15 minutos, antes escribes tu contraseña. A partir de ahí:

- una barra en lo alto de cada página dice qué estás viendo, con qué rol y hasta cuándo;
- solo puedes leer: se rechaza todo lo que cambiaría algo;
- vale para esa categoría o ese curso y todo lo que contiene. Si vas a otra parte del campus, la vista termina;
- termina cuando pulsas **Salir de la vista**, cuando cierras sesión o al cabo de una hora.

Ves lo que ve **cualquiera** con ese rol, nunca los datos de una persona concreta. Si el rol no puede entrar en el curso, la barra lo dice. Tus otros navegadores siguen mostrando el campus con tus propios roles, y los tokens de API nunca ven como otro rol. El inicio y el fin quedan escritos en el registro de auditoría.
