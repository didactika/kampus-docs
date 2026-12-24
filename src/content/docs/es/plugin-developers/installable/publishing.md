---
title: Firmar y publicar
description: Tu clave, el paquete, qué publicar con él y qué cambia entre dos versiones.
sidebar:
  order: 9
---

## Tu clave

Un campus solo acepta paquetes de los editores que ha aceptado, por su clave.

```bash
kampus plugin key publisher.key
```

Escribe tu **clave privada** en ese archivo y dice la **pública**.

- La clave privada firma. Quien la tiene publica en tu nombre, y un campus no puede distinguirlo. Tenla fuera de cualquier repositorio, con una copia en un lugar seguro, como un gestor de contraseñas. En una integración continua, dala como secreto.
- La clave pública es para todos. Publícala donde la gente ya confía en ti, como tu sitio web, y no solo junto a los paquetes.

Si la pierdes o la consigue otra persona, crea otra y avisa a los administradores: quitan la antigua, aceptan la nueva con el mismo nombre y tus plugins siguen. Ese nombre puede tener varias claves a la vez, así que puedes cambiarla sin prisa.

## El paquete

```bash
kampus plugin pack local_suggestions --key publisher.key
```

Compila el plugin, lo comprueba como lo haría un campus, lo firma y escribe `<tipo>_<nombre>-<versión>.kplugin`. Quien recibe uno ve qué es con:

```bash
kampus plugin show local_suggestions-0.1.0.kplugin
```

Un `.kplugin` es un zip con el manifiesto, el componente, los textos, los iconos y la firma, y nada más. La firma cubre todos los archivos, así que no se puede cambiar, añadir ni quitar nada.

Sin `--key`, el paquete no va firmado. Un campus solo lo acepta si quien lo opera lo ha permitido, lo que está pensado para un campus donde se escriben plugins.

## Qué publicar

Pon el paquete donde se pueda descargar, como las versiones publicadas de tu repositorio, con:

- Qué hace, con una imagen.
- Qué pide y por qué, y qué datos personales guarda.
- Qué versiones de las interfaces necesita.
- Tu clave pública, o dónde está.
- Qué cambió en cada versión.
- Cómo avisar de un problema, y de un fallo de seguridad [en privado](/es/plugin-developers/quality/security/#if-somebody-finds-a-hole).

:::note[Estado]
No hay un catálogo de plugins. Cada administrador recibe el paquete de su editor.
:::

Tu plugin solo habla con Kampus por sus interfaces, pero el kit con el que se compila, `kampus-sdk`, es parte de Kampus y tiene su licencia, la AGPL, versión 3 o posterior. Elige `AGPL-3.0-or-later` salvo que tengas un motivo.

## Una versión nueva

1. Cambia `version` en el manifiesto. Un campus nunca vuelve a aceptar la misma, ni una anterior.
2. Si cambia una tabla, añade un paso. No toques los que se publicaron.
3. Pasa las pruebas, empaqueta y publica.

| Cuando la recibe un campus | Qué ocurre |
| --- | --- |
| Pide lo mismo que antes | Un administrador la revisa y la acepta, y ocupa el lugar de la otra |
| Pide más | Lo nuevo aparece marcado. La versión anterior sigue hasta que alguien acepta |
| Es de otro editor | Se rechaza |
| Falla un paso de sus tablas | Todo queda como estaba |

Tu plugin puede hacer algo en ese momento, en `upgraded`, con sus tablas listas:

```rust
fn upgraded(from: &str) -> Result<()> { … }
```

Que sea breve. Si responde un problema, la versión no se instala. Para lo que tarda, deja una tarea.

### No rompas lo que tienen las personas

- No cambies el nombre de un permiso, un ajuste, una página o un evento: los roles, los valores, los menús y las reglas apuntan a ellos.
- No cambies `id`, `type` ni `name`. Sería otro plugin.

## En qué campus funciona

`sdk = "^1.0"` dice que funciona con la versión 1 de las interfaces, desde la 1.0. Dentro de una versión mayor solo crecen, así que lo que publicas hoy funciona en los campus de mañana sin compilarlo otra vez. Si usas algo que llegó en la 1.2, escribe `^1.2`, y un campus anterior dice por qué no lo acepta.

## Siguiente

- [Límites y fallos](/es/plugin-developers/installable/limits/)
- [La guía de administradores](/es/administrators/plugins/), para verlo desde el otro lado
