---
title: Vistas
description: Qué puede mostrar un plugin, cómo actúa una persona en ello y cómo dice que algo está mal.
sidebar:
  order: 6
---

Un plugin no envía HTML, ni estilos, ni scripts. Responde una **vista**, que dice *qué* mostrar, y el campus la dibuja. Así tiene el aspecto del resto del campus, sigue su tema, funciona con teclado y con lector de pantalla y cabe en un teléfono, sin que hagas nada.

```rust
View::new()
    .title(text("name"))
    .with(Text::new(text("welcome")))
    .with(List::new(items).empty(text("none")))
```

El título es el de la página o, en un widget, el encabezado sobre su contenido. Una vista sin nada no muestra nada, y entonces un widget no deja hueco.

## Elementos

| Elemento | En Rust | Qué es |
| --- | --- | --- |
| Encabezado | `Heading::new("…")`, `Heading::detail("…")` | Un título dentro de la vista |
| Texto | `Text::new("…")` | Un párrafo, con sus saltos de línea. No se lee ningún formato en él |
| Número, día, momento | `Number`, `Day::new("2027-01-31")`, `Moment::new(at)`, `Moment::ago(at)` | Escritos como los escribe la persona, en su zona horaria. No escribas nunca una fecha como texto |
| Insignia | `Badge::new("Late", Tone::Warning)` | Un estado |
| Progreso | `Progress::new("Read", 3.0, 10.0)` | Cuánto se ha hecho de lo que hay |
| Enlace | `Link::new("See all", "/local/suggestions/all")` | A una página del campus o, por `https`, a otro sitio |
| Botón | `Button::new("Done", "done")` | Una acción tuya |
| Fila | `Row::new().with(…)` | Varios de los anteriores en una línea |
| Imagen | `Image::new(file, "What it shows")` | Un archivo de tu plugin |
| Aviso | `Notice::new("…", Tone::Info)` | Algo que conviene ver |
| Lista | `List::new(items)` | Cosas, cada una con lo que va debajo, adónde lleva y lo que va al final |
| Datos | `Facts::new().with("Group", Text::new("A"))` | Nombres con sus valores |
| Tabla | `Table::new("Marks").column("Name").figures("Mark").row([…])` | Filas y columnas; `figures` es una columna de números |
| Formulario | `Form::new("Send", Press::new("leave"))` | Lo que rellena la persona |
| Sección | `Section::new("Today").with(…)` | Elementos que van juntos, con un título |
| Columnas | `Columns::new().with([…])` | Elementos uno al lado de otro, y uno debajo de otro cuando no hay sitio |

Los tonos son `Neutral`, `Info`, `Success`, `Warning` y `Danger`. Tú dices qué significa algo, y el tema dice su color.

## Acciones

Un botón dice el nombre de una acción y lo que recibe:

```rust
Button::new(text("remove"), "remove")
    .input(json!({ "id": reminder.id }))
    .weight(Weight::Danger)
    .confirm(text("remove.title"), text("remove.text"))
```

- `weight` es cuánto importa: `Main` para uno en cada vista, `Normal`, `Quiet`, y `Danger` para lo que no se puede deshacer.
- `confirm` pregunta antes. Úsalo en lo que pierde algo.

En `act`, tu plugin lo hace y responde una o varias de estas cosas:

| Respuesta | Qué ocurre |
| --- | --- |
| `Answer::view(view)` | Otra vista ocupa el lugar de la que se veía |
| `.toast(Tone::Success, "…")` | Un mensaje breve sobre la página |
| `Answer::go_to("/local/suggestions")` | La persona va a una página del campus |
| `Answer::new()` | No cambia nada |

:::caution
Lo que recibe una acción viene de un navegador, y quien lo envía puede cambiarlo. Mira otra vez si esa persona puede hacer eso con esa cosa, aunque solo hayas mostrado el botón a quien puede.
:::

## Formularios

```rust
Form::new(text("leave"), Press::new("leave"))
    .field(Field::line("title", text("title"), "", 100).required())
    .field(Field::new("day", text("day"), Input::Day { value: None }).hint(text("day.hint")))
```

| Campo | Tu acción recibe |
| --- | --- |
| `Line`, `Lines` | Un texto, vacío cuando no se escribió nada |
| `Number` | Un número, o nada |
| `Day` | `"2027-01-31"`, o nada |
| `Moment` | Un instante, o nada. La persona lo elige en su zona horaria |
| `Switch` | `true` o `false` |
| `One` | El valor de la opción, vacío cuando no se eligió ninguna |
| `Several` | Una lista de valores |

Léelos en una estructura con `action.filled()`. Lo que puede faltar es un `Option`. Para saber de qué cosa trata el formulario, da un `input` a su `Press` y léelo con `action.form_input()`.

### Lo que está mal en un campo

```rust
return Err(Problem::invalid("suggestions.empty").field("text", "required"));
```

La persona conserva lo que escribió y lee el motivo bajo el campo. Estas reglas tienen un texto en cada idioma del campus: `required`, `length`, `min_length`, `max_length`, `max`, `range`, `positive`, `one_of`, `format`, `email`, `url`, `exists`, `repeated` y `time_zone`. Con cualquier otra se lee que el valor no se acepta.

## Listas por páginas

Una lista y una tabla dicen cómo llegar a sus otras páginas. El campus dibuja las flechas y llama a tu acción:

```rust
let turn = |to: u32| Press::new("turn").input(to);
let pages = view::Pages {
    text: None,
    previous: (number > 1).then(|| turn(number - 1)),
    next: more.then(|| turn(number + 1)),
};
```

## Límites

| | |
| --- | --- |
| Elementos de una vista, y niveles de uno dentro de otro | 5 000 y 6 |
| Un texto; un nombre, como una etiqueta o un título | 10 000 caracteres; 300 |
| Columnas de una tabla; opciones de un campo | 20; 500 |
| Lo que un botón dice que recibe su acción | 4 KiB |
| Lo que una persona envía con una acción | 256 KiB |

Una vista que los supera no se muestra, y cuenta como un fallo del plugin.

## Siguiente

- [Lo que un plugin puede pedir al campus](/es/plugin-developers/installable/campus/)
- [Pruebas](/es/plugin-developers/installable/testing/)
