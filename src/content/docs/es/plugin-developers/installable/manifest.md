---
title: El manifiesto
description: Cada parte de kampus-plugin.toml, las capacidades y su riesgo, las tablas, los textos y el icono.
sidebar:
  order: 5
---

`kampus-plugin.toml` cuenta al campus todo sobre un plugin antes de que se ejecute nada de su código. Lo que no declara no existe, y una palabra que el campus no conoce es un error.

## Quién es

```toml
[plugin]
id = "org.example.reminders"
type = "widget"
name = "reminders"
version = "0.1.0"
publisher = "org.example"
sdk = "^1.0"
license = "AGPL-3.0-or-later"
summary = "The reminders each person writes for themselves."
homepage = "https://www.example.org/reminders"
```

| Campo | Qué es |
| --- | --- |
| `id` | Su identificador, un dominio tuyo escrito al revés. **No cambia nunca**: con él sabe un campus que un paquete es una versión de un plugin que ya tiene |
| `type` | `widget` o `local` |
| `name` | Su nombre entre los de su tipo: letras minúsculas, cifras y `_`, 32 como máximo. Con el tipo delante, `widget_reminders`, es su nombre en el campus |
| `version` | [Semántica](https://semver.org). Un campus solo acepta una más nueva |
| `publisher` | Quién lo firma, tal como el campus conoce tu clave |
| `sdk` | Las versiones de las [interfaces](/es/reference/plugin-interfaces/) con las que funciona. `^1.0` es cualquier versión 1 |
| `license` | Su licencia, como expresión SPDX |
| `summary` | Qué hace, en una frase en inglés. Las personas leen en su lugar el texto `about` |
| `homepage` | Dónde leer sobre él. Opcional |

## Capacidades

Lo que un plugin pide, cada cosa con su motivo. Un administrador las lee en este orden de riesgo y las acepta todas o ninguna.

```toml
[capabilities]
storage = "Keeps the suggestions."
"read:people" = "Shows who left each one."
"http:api.example.org" = "Sends each suggestion to the panel of the school."
```

| Capacidad | Permite | Riesgo |
| --- | --- | --- |
| `http:<sitio>` | Peticiones HTTPS a ese sitio | Alto |
| `read:people` | Los nombres de las personas, como los ve quien mira | Alto |
| `read:courses` | Los cursos, como los ve quien mira | Medio |
| `files` | Archivos propios | Medio |
| `listen` | Enterarse de los eventos que enumera | Medio |
| `storage` | Sus propias tablas | Bajo |
| `events` | Publicar sus propios eventos | Bajo |
| `jobs` | Sus tareas | Bajo |

Saber quién llama, los permisos, los ajustes, los textos y el registro no necesitan ninguna.

- **Escribe el motivo para una persona.** «Muestra quién dejó cada una» ayuda a decidir; «lo necesita el plugin», no.
- Pide solo lo que usas. En una versión nueva, lo que añades la detiene hasta que un administrador vuelve a aceptar.
- Un sitio se escribe entero. No hay `*`, ni direcciones en números, ni nombres de una red interna.

## Lo que añade

Todo se nombra sin el nombre del plugin. El campus lo pone delante: el permiso `read` de `local_suggestions` es `local_suggestions.read`.

### Permisos

```toml
[[permissions]]
name = "read"
kind = "read"
risks = ["personal_data"]
lowest = "campus"
roles = ["campus_administrator", "manager"]
```

| Campo | Valores |
| --- | --- |
| `kind` | `read` o `write` |
| `risks` | `personal_data`, `configuration`, `script_injection`, `data_loss`, `trust_escalation`, `spam` |
| `lowest` | El lugar más bajo donde tiene sentido: `campus`, `category`, `course`, `section`, `activity`… |
| `roles` | Quién lo tiene desde el principio: el código de los [roles](/es/reference/permissions/) de un campus nuevo, como `manager`, `teacher` o `learner` |

### Ajustes

```toml
[[settings]]
name = "kept_days"
type = "integer"
min = 1
max = 30
default = 30
```

| `type` | Sus propios campos |
| --- | --- |
| `boolean` | `default` |
| `choice` | `options`, `default` |
| `integer` | `min`, `max`, `default` |
| `text` | `max`, `default` |
| `rich_text` | `max` |

`levels` dice dónde se puede fijar, `["campus"]` si no se indica; y `permission`, qué permiso tuyo lo fija. Sin él, lo fija quien gestiona los plugins.

### Eventos, eventos que escucha y tareas

```toml
[[events]]
name = "suggestion_left"
summary = "Somebody left a suggestion."
fields = ["suggestion"]

[[listeners]]
event = "courses.course_created"

[[jobs]]
name = "forget"
summary = "Deletes a suggestion whose days are over."
attempts = 5
backoff_seconds = 30
schedule = "0 3 * * *"
```

- En un evento, `fields` son los campos de su contenido; `personal`, los que tienen datos personales; y `audited = true` escribe cada uno en el registro de actividad.
- Los eventos que un plugin puede escuchar están en [la referencia](/es/reference/events/). Se nombran uno a uno: nadie los escucha todos.
- Una tarea sin `schedule` se ejecuta cuando el plugin la pide. `attempts` y `backoff_seconds` tienen los valores de arriba si no los dices. La espera se duplica cada vez.

### Páginas

Solo para un plugin local:

```toml
[[pages]]
name = "index"

[[pages]]
name = "all"
permission = "read"
```

### El widget

Solo para un widget:

```toml
[widget]
single = true

[[widget.sizes]]
page = "customise.dashboard"
min = [3, 4]
default = [4, 4]
max = [12, 4]
resize = "horizontal"
grows = true

[[widget.settings]]
name = "shown"
type = "integer"
min = 1
max = 50
default = 10
```

| Campo | Qué es |
| --- | --- |
| `single` | Una página lo tiene una vez como máximo |
| `page` | Una [clase de página](/es/reference/pages-and-widgets/): `customise.dashboard` es el inicio de una persona, y `courses.course`, la página de un curso |
| `min`, `default`, `max` | Columnas y filas: hasta 12 y 24 |
| `resize` | `none`, `horizontal`, `vertical` o `both`. Los tamaños solo cambian en esa dirección |
| `grows` | Es tan alto como su contenido. Entonces `resize` es `horizontal` o `none`, y los tres tamaños tienen las mismas filas |

Los ajustes de un widget son de los mismos tipos. `required` y `translatable` son para textos: el segundo se escribe en cada idioma, y tu plugin recibe el de la persona.

## Tablas

```toml
[[migrations]]
name = "the reminders"

[[migrations.tables]]
name = "reminder"
key = ["id"]
indexes = [["account", "created_at"]]
columns = [
    { name = "id", type = "uuid" },
    { name = "account", type = "account" },
    { name = "text", type = "text", max = 200 },
    { name = "created_at", type = "timestamp" },
]
```

| Tipo | Qué contiene |
| --- | --- |
| `uuid` | Un identificador. Con `references = "<tabla>"`, el de una fila de otra tabla tuya, y desaparece con ella |
| `text` | Un texto: 255 caracteres, o hasta 50 000 con `max`. `options` enumera los únicos que admite |
| `integer`, `decimal`, `boolean` | Un número entero; uno con cuatro decimales; sí o no |
| `date`, `timestamp` | Un día; un instante |
| `json` | Un documento de 64 KiB como máximo |
| `account` | Una persona. **Datos personales**: mira más abajo |
| `course`, `course_module`, `scope` | Algo del campus. La fila desaparece cuando lo hace aquello |

Una columna es obligatoria salvo que diga `optional = true` o tenga un `default`. `key` distingue una fila de otra, `unique` son otras columnas que no comparten dos filas, e `indexes`, aquellas por las que se buscan o se ordenan tus filas.

### Cambiarlas

Cada `[[migrations]]` es un paso. Añade uno por cada cambio y **no toques nunca uno publicado**: un campus que ya lo ha aplicado rechaza el paquete.

Un paso añade tablas, columnas (`[[migrations.columns]]`) e índices (`[[migrations.indexes]]`). Ninguno quita nada, así que una versión que sale mal nunca pierde lo que escribieron las personas.

### Datos personales

Lo que hay en una fila con una `account` es de esa persona. Cuando pide sus datos, el campus se los da, y cuando se elimina su cuenta, elimina la fila. Si la columna es `optional`, la fila se queda sin ella. No escribes nada para eso. Si una fila dice algo de una persona, pon en ella su cuenta.

## Textos

`strings/<idioma>.json`, un archivo por idioma. El inglés es necesario, con el nombre del plugin. Cada clave empieza por el nombre del plugin en el campus:

| Clave | Dónde se lee |
| --- | --- |
| `widget_reminders.name` | El nombre del plugin, en todas partes |
| `widget_reminders.about` | Qué hace, en una frase |
| `widget_reminders.setting.shown` | El nombre de un ajuste. Con `.hint`, su ayuda |
| `widget_reminders.choice.<ajuste>.<opción>` | Una opción de un `choice` |
| `local_suggestions.read.permission` | Lo que deja hacer un permiso |
| `local_suggestions.suggestion_left.event` | Lo que cuenta un evento |
| `local_suggestions.forget.job` | Lo que hace una tarea |
| `local_suggestions.page.all` | El nombre de una página |

Los demás son tuyos y los lees con `text("none")`. Un texto con `{name}` recibe su valor de `text_with("left", &[("name", &name)])`.

Un campus llama a las cosas a su manera: un curso puede ser una *asignatura*. No escribas esas palabras: pídelas con `term("courses.course")`. Están en [la referencia](/es/reference/features-and-terms/).

## El icono

`icons/plugin.svg` es el icono del plugin. Se dibuja en un solo color, el del tema, así que solo se leen su caja y sus trazos: ni colores, ni grupos, ni degradados. [Material Symbols](https://fonts.google.com/icons) tiene esa forma, y son los iconos del resto del campus.

## Siguiente

- [Vistas](/es/plugin-developers/installable/views/)
- [Lo que un plugin puede pedir al campus](/es/plugin-developers/installable/campus/)
