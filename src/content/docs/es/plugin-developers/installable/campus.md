---
title: Lo que un plugin puede pedir al campus
description: Quién llama, permisos, ajustes, datos, eventos, tareas, archivos, cursos, personas e internet, con ejemplos.
sidebar:
  label: Pedir al campus
  order: 7
---

Tu plugin solo llega al campus por estas funciones. Cada una responde lo que vería **la persona para la que trabaja**: lo que no puede ver es como si no existiera. En la [referencia](/es/reference/plugin-interfaces/) está cada campo.

## Quién, dónde y cuándo

```rust
let caller = caller();          // la cuenta, el idioma, la zona horaria, el instante…
let me = signed_in()?;          // la cuenta, o un error con un visitante
let here = scope()?;            // el campus, el curso o la actividad de la llamada
let id = new_id();              // un identificador nuevo, ordenado por tiempo
```

`caller().now` es el instante de la llamada. No hay otro reloj, ni más números al azar que los de `new_id`.

## Permisos

```rust
if may("local_suggestions.read") { … }
```

Admite uno tuyo o uno [del campus](/es/reference/permissions/), escrito entero. En una tarea y en un evento nadie tiene ninguno.

## Ajustes y textos

```rust
let days: u32 = setting("kept_days")?;
let title = text("page.all");
let left = text_with("left", &[("count", &total)]);
let course = term("courses.course");
```

`setting` responde el valor que se aplica donde está la llamada: un curso puede tener otro que su campus.

## Tus tablas

```rust
use kampus_sdk::storage::{self, Comparison};

let late: Vec<Loan> = storage::rows("loan")
    .eq("account", me)
    .only("due_on", Comparison::Lt, today)
    .ascending("due_on")
    .page(50, 0)
    .read()?;
```

| Para… | Usa |
| --- | --- |
| Leer | `.read()`, `.first()`, `.count()` |
| Elegir filas | `.eq(…)`, `.one_of(…)`, `.only(columna, comparación, valor)` |
| Añadir una fila; añadirla o cambiar la que tiene su clave | `storage::insert(tabla, &fila)`, `storage::put(tabla, &fila)` |
| Cambiar o eliminar las filas elegidas | `.update(&json!({ … }))`, `.delete()` |
| Hacer los cambios, todos o ninguno | `storage::apply([ … ])` |

- **Lee una vez, no una por fila.** Pide las filas de todo lo que muestras con `one_of`. Una página puede preguntar 200 veces al campus, y cada una lleva su tiempo.
- Una fila es una estructura con un campo por columna. Lo que es `optional` en la tabla es un `Option`.
- Cambiar y eliminar necesitan al menos una condición, para que nadie vacíe una tabla por error.
- Una lectura da 500 filas como máximo, y un `apply` admite 500 cambios.

No hay SQL, ni tablas de otros.

## Eventos

Publicas los tuyos en la lista de cambios, así que solo se cuentan si los cambios se quedan:

```rust
storage::apply([
    storage::insert("suggestion", &left)?,
    storage::publish("suggestion_left", Some(&left.id), &json!({ "suggestion": left.id }))?,
])?;
```

Para enterarte de los del campus, enuméralos en el manifiesto y escribe `happened`:

```rust
impl Plugin for Welcome {
    fn happened(event: &Happened) -> Result<()> {
        let greeting = json!({ "id": event.id, "course": event.object, "at": event.at });
        storage::apply([storage::put("greeting", &greeting)?]).map(drop)
    }
}
```

Un evento puede llegar dos veces y en otro orden. Aquí su propio identificador es la clave de la fila, y `put` deja una. Si respondes un problema, se te cuenta otra vez más tarde; `Problem::not_found` dice que no queda nada que hacer.

## Tareas

`storage::enqueue(nombre, &contenido, segundos)` deja trabajo para más tarde, en la misma lista de cambios, y `run` lo hace. Una tarea también puede ejecutarse dos veces. Dale identificadores y nada personal: lo que lleva lo ve quien opera el campus.

Úsalas para lo que es lento. Una página tiene 5 segundos, y una tarea, 60.

## Archivos

```rust
use kampus_sdk::files;

let file = files::write("chart.png", &bytes)?;
let image = Image::new(file.id, text("chart"));
```

Los archivos son del lugar de la llamada: los que se escriben en un curso se encuentran en ese curso. Se analizan como cualquier otro, cuentan en el espacio del campus y tienen 1 MiB como máximo cada uno.

## Cursos y personas

```rust
use kampus_sdk::{courses, people};

let mine = courses::mine(None)?;
let names = people::names(&accounts)?;
let class = people::of_course(&course.id, None)?;
```

Guarda la cuenta en tus tablas, y nunca el nombre: un nombre cambia, y cuando la persona se va tiene que desaparecer. `names` omite los que la persona no puede ver, así que cuenta con que falte alguno.

Las listas llegan en partes de 100 cursos o 200 personas. Para la parte siguiente, da el último que recibiste.

## Internet

```rust
use kampus_sdk::http;

let forecast: Forecast = http::get("https://api.example.org/forecast?city=1").send()?.document()?;
```

- Solo `https`, solo los sitios de tu manifiesto, y nunca la red interna del campus. Una redirección se responde como llega y no se sigue.
- Mientras muestras algo, solo `GET`. Una página pregunta 5 veces como máximo, y todo tiene que caber en sus 5 segundos, que espera la persona. Es mejor preguntar en una tarea, guardar la respuesta en una tabla y mostrar eso.
- No escribas un secreto en el plugin: quien tiene el paquete puede leerlo. Pídelo en un ajuste del campus.

## El registro

```rust
log::warn("the panel did not answer");
```

Va al registro del servidor, con tu plugin y la petición. Ahí no se escribe nada personal.

## Siguiente

- [Pruebas](/es/plugin-developers/installable/testing/)
- [Límites y fallos](/es/plugin-developers/installable/limits/)
