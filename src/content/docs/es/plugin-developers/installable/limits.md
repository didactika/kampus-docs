---
title: Límites y fallos
description: Cuánto puede usar un plugin, qué ocurre cuando falla y qué mirar cuando un campus rechaza un paquete.
sidebar:
  order: 10
---

## Cada llamada

| | Una página o una acción | Una tarea o un evento |
| --- | --- | --- |
| Tiempo | 5 s | 60 s |
| Instrucciones | 1 000 millones | 50 000 millones |
| Memoria | 64 MiB | 64 MiB |
| Preguntas al campus | 200 | 5 000 |
| Peticiones a internet | 5 | 50 |
| Respuesta | 512 KiB | 512 KiB |

Están lejos de lo que necesita una página. Si te acercas a uno, casi siempre es una lectura dentro de un bucle o una lista sin páginas.

## Cada cosa

| | |
| --- | --- |
| Filas de una lectura; condiciones; filas que se saltan antes | 500 y 4 MiB; 20; 100 000 |
| Cambios de un `apply` | 500 |
| Lo que lleva un evento o una tarea | 64 KiB |
| La espera de una tarea | 30 días |
| Una petición a internet y su respuesta | 1 MiB cada una, 10 s |
| Un archivo del plugin | 1 MiB |
| Tablas; columnas de una; índices de una | 40; 60; 12 |
| El paquete; su componente | 11 MiB; 10 MiB |

Los de lo que se muestra están en [vistas](/es/plugin-developers/installable/views/#límites).

## Cuando falla

Un fallo es un `panic`, un límite o una vista que el campus no conoce. Un `Problem` **no** es un fallo: es una respuesta.

- Esa llamada termina, y una lista de cambios que no acabó no deja nada. La persona lee que el plugin no está disponible, y el resto de la página sigue.
- El campus lo anota. Un administrador lo ve en la pestaña **Fallos** del plugin.
- Tras 5 fallos seguidos, el campus deshabilita el plugin y avisa a quien gestiona los plugins.

Así que no uses `unwrap` con algo que viene de fuera. Responde un problema.

## Cuando un campus rechaza el paquete

`kampus plugin pack` hace las mismas comprobaciones que un campus, así que casi todo esto se te dice en tu equipo:

| Dice | Mira |
| --- | --- |
| `the code was not compiled` | Lo que dice arriba el compilador. Si no encuentra `core` o `std`, `rustup target add wasm32-unknown-unknown` |
| `you may want to retry without the offline flag` | La imagen de la herramienta trabaja sin red y solo tiene lo que usa un plugin nuevo. Si el tuyo usa otro crate, escribe `-e CARGO_NET_OFFLINE=false` detrás de `--rm` en el nombre corto del [primer paso](/es/plugin-developers/installable/start/#1-la-herramienta) |
| `the code is not a plugin` | La línea `kampus_sdk::widget!` o `kampus_sdk::pages!`. Tampoco funciona un crate que pide algo al sistema: archivos, hilos, reloj, números al azar |
| `capabilities.storage: required` | Declaras tablas, eventos, tareas o eventos que escuchas, y no su capacidad |
| `widget.sizes[0]: size` | Los tamaños no van de menor a mayor, o cambian en una dirección que `resize` no dice. Con `grows`, las filas son las mismas en los tres |
| `migrations[1].reminder.due_on: optional_or_default` | Una columna que se añade tiene que ser opcional o tener un valor |

El resto solo lo puede decir un campus:

| Dice | Mira |
| --- | --- |
| No está firmado, o el editor no se ha aceptado | El administrador acepta antes tu clave pública. El editor del manifiesto y el nombre que escribió tienen que ser iguales |
| `widget.sizes[0].page`, `permissions[0].roles` o `listeners[0].event` | Ese campus no tiene esa página, ese rol o ese evento. Busca su nombre en [la referencia](/es/reference/) |
| La versión no es más nueva | Sube `version` |
| Ha cambiado un paso de sus tablas | Tocaste un `[[migrations]]` ya publicado. Déjalo como estaba y añade otro |

## Seguridad

El campus trata a cada plugin como si quisiera hacerle daño. Eso protege al campus de tu plugin; proteger a unas personas de otras **dentro** de tu plugin es tu trabajo:

- En cada lectura y en cada cambio, pide las filas de quien puede verlas.
- Comprueba en la acción lo que comprobaste en la página.
- Muestra lo que alguien escribió con `Text`: nunca se lee como HTML.
- Envía a internet solo lo necesario, y dilo en el motivo de la capacidad.

## Siguiente

- [Las interfaces](/es/reference/plugin-interfaces/)
