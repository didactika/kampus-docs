---
title: Plugins instalables
description: Los plugins que un administrador instala desde un archivo en un campus en marcha, cuándo escribir uno y qué puede hacer.
sidebar:
  label: Qué clase elegir
  order: 1
---

<!-- covers: buildPlugin -->

Un plugin instalable es **un archivo** que un administrador sube a un campus en marcha. No se compila nada de nuevo ni se reinicia el servidor: el administrador lee lo que el plugin pide hacer, lo acepta y funciona.

Está pensado para quien escribe algo para campus que no gestiona. Escribes un pequeño crate de Rust, lo pruebas en un campus en memoria y lo empaquetas con una orden.

## Dos clases de plugin

| | Instalable | Compilado con Kampus |
| --- | --- | --- |
| Cómo llega | Un administrador sube su paquete, en **Administración › Plugins** | Quien opera el campus añade su código a su copia de Kampus y la compila |
| Qué puede hacer | Solo lo que pidió y el administrador aceptó | Lo mismo que un módulo |
| Qué muestra | [Vistas](/es/plugin-developers/installable/views/): dice qué mostrar y el campus lo dibuja | Componentes de React propios |
| Sus datos | Sus propias tablas, descritas en su manifiesto | Tablas propias y los servicios del núcleo |
| Si falla | Termina esa llamada y el campus sigue | Es parte del servidor |
| Qué necesitas | Docker o Rust | Rust, Node, Docker y una copia de Kampus |
| Tipos | Widget y local | Widget, presentación de curso, actividad, local y los adaptadores |

**Empieza por un plugin instalable.** Elige uno compilado con Kampus cuando necesites algo de la segunda columna que la primera no tiene:

- un tipo de plugin que un campus todavía no instala, como una actividad;
- una interfaz que sus vistas no pueden expresar, como una pizarra o un reproductor;
- escribir en los datos del campus, y no solo en los tuyos;
- un puerto, como el correo o el almacenamiento.

Los capítulos que siguen a este, desde los [tipos de plugin](/es/plugin-developers/types/) hasta la [vida de un plugin](/es/plugin-developers/life/versions/), tratan de esa segunda clase. Están en inglés.

Si solo quieres conectar otro sistema, quizá no necesites un plugin: mira la [API HTTP](/es/integrators/).

## Cómo funciona

Un plugin es un [componente de WebAssembly](https://component-model.bytecodealliance.org/). El campus lo ejecuta aparte del servidor: no tiene archivos, ni red, ni reloj, salvo lo que el campus le da, y cada llamada tiene un límite de tiempo y de memoria.

1. Alguien abre una página donde está tu widget.
2. El campus llama a tu plugin y le dice quién mira, dónde y en qué idioma.
3. Tu plugin lee sus tablas y responde una vista.
4. El campus comprueba la vista y la dibuja con sus propios componentes, así que tiene el aspecto del campus en cualquier dispositivo y con cualquier tema.
5. Cuando la persona pulsa un botón de la vista, el campus vuelve a llamar a tu plugin y dibuja lo que responde.

Tu plugin no guarda nada en memoria entre dos llamadas. Lo que tiene que durar va en sus tablas.

## Los tipos

| Tipo | Añade | Tutorial |
| --- | --- | --- |
| **Widget** | Algo en las páginas dispuestas en cuadrícula: el inicio de cada persona, la página de un curso | [Un widget](/es/plugin-developers/installable/widget/) |
| **Local** | Páginas propias y trabajo en segundo plano | [Un plugin local](/es/plugin-developers/installable/local/) |

:::note[Estado]
Lo siguiente son las actividades. Los demás tipos (presentación de curso, matrícula, autenticación, informe, pregunta y tema) tienen el nombre reservado: un campus que recibe uno dice que todavía no lo ejecuta.
:::

## Siguiente

- [Tu primer plugin instalable](/es/plugin-developers/installable/start/)
- [Las interfaces](/es/reference/plugin-interfaces/), generadas del archivo que lee el campus
