---
title: Pruebas
description: Cómo probar un plugin instalable en un campus en memoria, como cada persona, con lo que rechazaría el campus.
sidebar:
  order: 8
---

`kampus plugin test <carpeta>` compila tu plugin, lo empaqueta, lo lee como un campus y lo ejecuta en el mismo motor, con sus límites y solo con las capacidades que pide. El campus de alrededor está en memoria. Si las pruebas pasan, un campus acepta el paquete.

Para ejecutar solo algunas, di qué tiene su nombre: `kampus plugin test widget_reminders -- a_reminder`.

## Una prueba

```rust
use kampus_sdk_tools::{Campus, written};
use serde_json::json;

#[test]
fn nobody_sees_or_ends_the_reminder_of_another() {
    let campus = Campus::here();
    let (ana, luis) = (campus.person("Ana"), campus.person("Luis"));
    campus
        .seat(ana)
        .fill("add", &json!({ "text": "Bring the book" }))
        .unwrap();
    let id = campus.table("reminder")[0]["id"].clone();

    let answer = campus.seat(luis).press("done", &json!({ "id": id })).unwrap();
    assert!(!written(&answer.view.unwrap()).contains("Bring the book"));
    assert!(written(&campus.seat(ana).widget().unwrap()).contains("Bring the book"));
}
```

`Campus::here()` es un campus nuevo con tu plugin instalado. Un **asiento** (`seat`) es alguien delante de una página: dice qué ve y qué hace. `written` convierte una vista en su texto, para buscar algo en ella.

## El campus

| Para… | Usa |
| --- | --- |
| Tener personas y cursos | `campus.person("Ana")`, `campus.course("Chemistry", &[ana, luis])` |
| Dar un permiso | `campus.allow(ana, "read")`, `campus.allow_in(course.scope, ana, "read")` |
| Cambiar un ajuste | `campus.set("kept_days", 7)` |
| Decir qué responde internet | `campus.answers("https://api.example.org/forecast?city=1", 200, r#"{…}"#)` |
| Leer una tabla tuya | `campus.table("reminder")` |
| Eliminar a alguien | `campus.forget(ana)` |
| Contar un evento | `campus.happens(…)` |
| Ejecutar una tarea | `campus.run("forget", &payload)` |
| Ver lo que publicó y lo que dejó para más tarde | `campus.inside().published`, `campus.inside().enqueued` |

## El asiento

| Para… | Un widget | Una página |
| --- | --- | --- |
| Verlo | `seat.widget()` | `seat.page("all?page=2")` |
| Pulsar un botón | `seat.press("done", &input)` | `seat.press_on("all", "turn", &json!(2))` |
| Enviar un formulario | `seat.fill("add", &values)` | `seat.fill_on("index", "leave", &values)` |

`campus.visitor()` es alguien que no ha iniciado sesión. `seat.reading("es")` lee en otro idioma, `seat.at(course.scope)` está en un curso y `seat.with("shown", 1)` cambia ahí un ajuste del widget.

Lo que rechazan el plugin o el campus es un error con su `kind`, su `code` y sus `fields`. Si el plugin se rompe o supera un límite, la prueba falla y dice dónde.

## Qué probar

- Lo que hace cada acción, y lo que dice cuando algo está mal.
- Que **una persona nunca ve ni cambia lo que es de otra**. Haz lo que la página no le dejaría: pulsa un botón con el identificador de otra persona.
- Lo que encuentran un visitante y alguien sin el permiso.
- Una tarea y un evento dos veces.
- Que lo que deja una cuenta eliminada se muestra bien.
- Nada, uno y más de los que caben en una página.

## Lo que las pruebas no dicen

El campus en memoria no es la base de datos: ordena los textos de otra manera. Tampoco dibuja. Antes de publicar, instala el plugin en un campus tuyo y míralo.

## Siguiente

- [Fírmalo y publícalo](/es/plugin-developers/installable/publishing/)
