---
title: Calificación
description: Las escalas, las letras y la forma de mostrar las calificaciones de las que parten todos los cursos del campus.
sidebar:
  order: 3.5
---

Disponible desde 0.1.0.

**Administración › Calificaciones › Calificación** guarda aquello con lo que califican todos los cursos del campus. Un curso puede definir lo suyo en **Calificaciones › Escalas y letras**, una página que funciona igual; gana lo que se fija más cerca del curso. Necesitas `records.manage` en el campus.

![La página de calificación, con cómo se muestran las calificaciones, sus decimales y las escalas](../../../../assets/guides/es/grading.png)

## Cómo se muestran las calificaciones

| Ajuste | Qué hace |
| --- | --- |
| **Cómo se muestran las calificaciones** | **Puntos**, tal como se ponen; **Porcentaje**, la parte del rango del registro; o **Letra**, para lo que tiene que haber letras: donde no las hay se muestra el porcentaje |
| **Decimales de una calificación** | Cuántos se muestran, 2 si no lo cambias. Kampus solo redondea al mostrar una calificación, nunca al calcular |

Ninguno cambia la calificación que se guarda, así que puedes cambiarlos a mitad de curso. El menú de cada uno lo bloquea para los cursos, o vuelve al valor heredado.

## Escalas

Una escala califica con palabras en lugar de números.

1. Elige **Añadir una escala**.
2. Dale un **Nombre**, como «Logro». Es lo que lee el profesorado al elegir una.
3. Escribe sus **Valores**, uno en cada línea, del más bajo al más alto: «Por lograr», «Suficiente», «Bien», «Excelente». Tiene que haber al menos dos, todos distintos.

Desde entonces el profesorado puede elegirla al añadir un registro de calificación del tipo **Escala**.

- **Editar** cambia su nombre o sus valores. Los valores solo cambian para los registros que se añadan desde entonces: los que ya usan la escala conservan los que tenían, así que ninguna calificación cambia de significado.
- **Retirar** deja de ofrecerla a los registros nuevos. Las calificaciones ya puestas con ella se quedan como están.
- Una escala que dice **Definida en un nivel superior** viene de la plataforma, o del campus si la miras en un curso. **Adaptar aquí** hace tu propia versión, que vale aquí y por debajo.

## Letras

Las letras dicen cómo se lee un porcentaje: A desde 90 %, B desde 75 %, y así.

1. Elige **Definir las letras**.
2. Escribe cada **Letra** y el porcentaje **Desde (%)** el que se aplica. **Añadir una letra** añade una fila, hasta veinte.
3. Una letra debe aplicarse desde 0 %, para que toda calificación tenga una, y no puede haber dos que empiecen en el mismo porcentaje.

Solo se ven donde las calificaciones se muestran con letras. **Editar las letras** las cambia para todos a la vez, porque lo que se guarda sigue siendo el número. **Quitar** retira las tuyas, y vuelven a aplicarse las del nivel superior, si las hay.

## En un curso

El profesorado hace lo demás en su curso: los registros de calificación y las categorías, cómo se suma cada total, y las propias calificaciones. Mira [Calificaciones](/es/teachers/grades/).
