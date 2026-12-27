---
title: Personalización
description: Las palabras que usa tu campus, las funciones que desactivas, los campos personalizados de los cursos, la disposición de las páginas, los menús, el tema y las reglas, por ámbito y copiados con paquetes.
sidebar:
  order: 4
---

Disponible desde 0.1.0.

La personalización cambia Kampus sin código. Todo se fija en un ámbito (la plataforma, un campus, una categoría, un curso o una sección) y vale ahí y debajo: gana el ámbito más cercano que lo fija, salvo que un ámbito superior lo **bloquee**. Cada respuesta dice de dónde viene su valor, y cada cambio queda registrado con quién lo hizo, el antes y el después.

## Los idiomas de tu campus

**Administración › General › Idiomas y zona horaria** muestra todos los idiomas para los que Kampus tiene textos, con cuánto está traducido cada uno. Activa los que ofrece tu campus: las personas eligen entre ellos, al pie de cada página y en su cuenta, y en ellos se escriben textos como las notificaciones. Un texto que a un idioma todavía le falta se lee en inglés, que es la base y siempre queda instalado.

El **Idioma predeterminado** es el de quien no ha elegido ninguno y cuyo navegador no solicita ninguno de los instalados. Para desinstalarlo, elige antes otro. Desinstalar un idioma no borra nada: instálalo de nuevo y todo lo escrito en él vuelve.

Quien administra la plataforma fija en la misma página los idiomas de todos los campus, y puede bloquearlos; entonces el campus los ve sin poder cambiarlos. Los idiomas nuevos llegan con una versión nueva de Kampus.

## La zona horaria de tu campus

En la misma página eliges la **Zona horaria del campus**. Quien no ha elegido una en su perfil lee en ella las fechas y las horas, y lo que se cuenta por días, como las visitas a un curso, usa sus días. Mientras no elijas ninguna, la página lo dice: cada persona ve la hora de su dispositivo y los días se cuentan en UTC. Elígela antes de que empiecen tus cursos, porque las visitas ya contadas conservan el día que tenían. Quien administra la plataforma puede fijarla para todos los campus.

## Las palabras de tu campus

Kampus llama a las cosas por su nombre habitual: curso, categoría, sección. Con `customise.term.manage` las renombras, por idioma, con singular y plural: una facultad puede llamar «asignaturas» a sus cursos mientras otra sigue con «cursos». Todas las páginas dicen entonces tu palabra: sus títulos, sus botones y sus mensajes. Un idioma que no renombras conserva la palabra declarada, y quitar tu palabra recupera la de arriba.

| Término | Inglés | Español |
| --- | --- | --- |
| `courses.category` | category / categories | categoría / categorías |
| `courses.course` | course / courses | curso / cursos |
| `courses.section` | section / sections | sección / secciones |

En los idiomas cuyas palabras tienen género, como el español, elige el de la tuya, para que concuerde lo que la acompaña: *Asignatura creada*, y no *Asignatura creado*. Si lo dejas vacío, tu palabra toma el género de la que sustituye.

Los correos y las notificaciones conservan por ahora el nombre habitual.

Bloquea una palabra para mantenerla en todos los ámbitos de debajo: renombrarla ahí se rechaza hasta que la desbloquees.

## Desactivar funciones

Con `customise.flag.manage` activas o desactivas funciones en un ámbito. Desactivar una oculta lo que ofrece ahí y conserva sus datos: al reactivarla vuelve todo.

| Función | Activa por defecto | Cuando está desactivada |
| --- | --- | --- |
| `courses.groups` | Sí | Nadie puede crear grupos en los cursos de debajo; los grupos existentes se mantienen |

Un curso o una sección pueden reactivar una función, salvo que un ámbito superior la bloquee desactivada. **Usar el valor predeterminado**, junto a una función que hayas fijado, quita lo que elegiste, y la función vuelve a estar como viene de forma predeterminada.

## Campos personalizados de los cursos

Con `customise.field.manage` en un campus o una categoría añades campos que tienen todos los cursos de debajo, por ejemplo créditos, un nivel o un tutor. Cada campo tiene un código único en su ámbito, un nombre y un tipo:

| Tipo | Guarda |
| --- | --- |
| Texto | Texto hasta su longitud (1000 caracteres si no fijas otra) |
| Entero | Un número entero |
| Fecha | Un día |
| Booleano | Sí o no |
| Opción | Una de sus opciones |
| Opciones | Cualquiera de sus opciones |
| Cuenta | Una persona del campus |

Un campo es **público**, lo ve quien ve el curso, o **privado**, solo con `customise.field.view`. Los profesores rellenan los campos de sus cursos con `customise.field.edit`. Cuando una categoría define un campo con el mismo código que uno del campus, a sus cursos se les aplica el suyo. Borrar un campo borra sus valores.

## Disposición de las páginas

El inicio y la página de un curso están hechos de **widgets** sobre una cuadrícula de doce columnas. Con `customise.layout.manage` los organizas, con el **Modo de edición** en la barra de la propia página: añadir, arrastrar, cambiar el tamaño, escribir los textos y abrir la configuración de cada uno. Se guarda a medida que lo haces.

| Widget | Muestra | Dónde |
| --- | --- | --- |
| Bienvenida | Un saludo con el aspecto del campus y, si tiene altura suficiente, las cifras de quien mira: sus cursos en curso, las próximas fechas y lo que no ha leído | Inicio |
| Mis cursos | Los cursos en los que participa quien mira, con cuánto lleva de cada uno | Inicio |
| Catálogo de cursos | Los cursos, con búsqueda y filtros | Inicio |
| Notificaciones recientes | Las últimas de quien mira | Inicio |
| Texto | Un título y un texto tuyos, en cada idioma | Ambas |
| Contenido del curso | Las secciones y actividades. Siempre está | Curso |
| Resumen del curso | El resumen, las fechas y los propietarios. Siempre está | Curso |
| Progreso, Calificaciones | Los de quien mira en el curso | Curso |
| Próximas fechas | En el inicio, las de todo lo que sigue quien mira; en un curso, las suyas | Ambas |

Los plugins instalados añaden más. Un campus que no ha organizado su inicio tiene la bienvenida, las próximas fechas, los cursos de quien mira y sus últimas notificaciones.

Una página sigue la disposición más cercana: la del curso, la de su categoría, la del campus. **Bloquear para los niveles inferiores**, en la barra de un widget, lo coloca en todas las páginas de debajo, donde no se puede mover ni quitar. Cada persona organiza **su propio inicio**, a partir del que se le da.

Un widget también puede mostrarse solo a quien tenga un permiso. Si un widget deja de estar instalado, la página se muestra sin él.

## Plantillas de página

En **Administración › Apariencia › Plantillas de página** preparas páginas distintas para personas o cursos distintos: un inicio para el profesorado y otro para quienes acaban de llegar, o una página para todos los cursos de una facultad.

1. **Añadir una plantilla** para el inicio o para la página de un curso. Parte de una página vacía o de la del campus.
2. En **Disposición**, activa el modo de edición y coloca sus widgets. Muestran sus nombres, porque el contenido depende de quien mira.
3. En **Audiencia**, di para quién es. Un inicio: personas por su rol, por la categoría o el curso en que están, por sus grupos, o una a una. Un curso: los de algunas categorías, o elegidos uno a uno.
4. En **Aplicación**, mira a cuántos alcanza y usa **Vista previa como una persona** para ver el inicio de alguien.

Las plantillas se **aplican por orden**, y la primera que alcanza a una persona o a un curso le da la página. Cambia el orden con **Subir** y **Bajar**: pon primero la más particular.

Quien ha organizado su página la conserva. Para cambiar eso:

| | |
| --- | --- |
| **Imponer la plantilla sobre las disposiciones de cada uno** | Se muestra a todas las personas que alcanza, tuvieran lo que tuvieran. Si dejas de imponerla, cada una recupera la suya |
| **Aplicar sobre las disposiciones de cada uno** | Descarta una vez las disposiciones que hizo cada una. No se puede deshacer, aunque pueden volver a organizar su página |

## El catálogo de cursos

En **Administración › Cursos › Catálogo** decides, por orden:

| | |
| --- | --- |
| **Filtros** | Por qué se acota: categoría, idioma, estado o un campo personalizado |
| **Campos de una tarjeta** | Lo que muestra un curso además de su nombre, categoría y resumen |
| **Órdenes** | Los que se pueden elegir. El primero es con el que se abre |
| **Búsquedas guardadas** | Búsquedas con nombre desde las que empezar, como «Cursos en inglés» |

Una lista que se deja vacía toma lo que se aplica por encima del campus, y **Usar la configuración del nivel superior** vuelve a ello en todas. Una categoría puede tener la suya.

## Menús

Los fijas en **Administración › Apariencia › Menús**. La navegación principal (`customise.main`) y los enlaces al pie de cada página (`customise.footer`) son menús que fijas con `customise.menu.manage`. Cada elemento tiene una etiqueta, una ruta del sitio (como `/my-courses`) o una dirección web, y opcionalmente el permiso que lo muestra; los elementos pueden contener elementos, hasta tres niveles y 100 en total. Cada persona ve solo los elementos que puede ver, y un elemento oculto oculta los de debajo.

## Tema

El tema fija el aspecto del sitio, con `customise.theme.manage`, en **Administración › Apariencia › Tema**, donde ves una vista previa antes de guardar. Ahí también, en **Nombre, logotipo y símbolo**, están el nombre del campus, su **Logotipo**, horizontal, para la cabecera de cada página y del correo, y su **Símbolo**, cuadrado, para junto al nombre. Los dos son imágenes PNG, JPEG o WebP de hasta 1 MB. El tema abarca los colores, las fuentes, el tamaño del texto, las esquinas, la densidad, el movimiento y si el sitio es claro u oscuro. Sigue Material Design, y sus valores por defecto son los colores de Didactika. Un ámbito fija solo los tokens que quiere cambiar; los demás vienen de arriba. Un tema bloqueado impide a los ámbitos de debajo cambiar nada.

| Tokens | Qué son |
| --- | --- |
| `brand` | El color de tu logo, que se usa en la cabecera y en el degradado de la marca |
| `primary`, `secondary`, `accent` | El color de lo elegido, lo activo o la acción principal; un color más discreto; un color para destacar |
| `neutral` | El color del que salen los fondos, las superficies y el texto |
| `danger`, `success`, `warning`, `info` | Lo que borra o falla, lo que está hecho, lo que pide atención, lo que informa |
| `font_family`, `font_family_brand` | Las fuentes del texto y de los títulos, como `"IBM Plex Sans", sans-serif` |
| `font_size` | El tamaño del texto normal, en píxeles (de 12 a 24); los demás tamaños lo siguen |
| `radius` | Lo redondeadas que son las esquinas, en píxeles (de 0 a 28); con 0 todas las formas son cuadradas |
| `density` | `comfortable`, o `compact` para controles más pequeños que dejan ver más en pantalla |
| `motion` | `full`, o `reduced` para no tener animaciones |
| `scheme` | `system` para seguir a cada dispositivo, o `light` o `dark` |

Los colores se escriben como `#rrggbb`. De cada uno Kampus saca una gama completa de tonos y elige, para el esquema claro y el oscuro, el tono de cada uso: botones, el texto sobre ellos, fondos suaves, bordes y superficies. Si el color que das es demasiado claro u oscuro para leerse, Kampus usa el tono más cercano del mismo color que sí se lee. Así, cada texto mantiene un contraste de al menos 4,5 a 1 sobre su fondo, como pide WCAG 2.2 AA, elijas los colores que elijas.

## Reglas

Una regla hace algo por sí sola cuando pasa algo: «cuando alguien se inscribe en un curso de esta categoría, añádelo al grupo Recién llegados». Con `customise.rule.manage` escribes reglas en un ámbito, y reaccionan a lo que pasa ahí y debajo. Cada regla tiene:

| Parte | Qué es |
| --- | --- |
| Disparador | Lo que pasa, como `enrol.enrolment_created` |
| Condiciones | Opcionales: comparaciones sobre lo que dice el evento (igual, distinto, uno de, presente), combinadas con todas, alguna y no |
| Acciones | Lo que hace, en orden, con sus parámetros, como `courses.add_to_group` con el grupo |

Las reglas nunca ejecutan código propio: solo las acciones que ofrecen las partes de Kampus. Solo puedes escribir una regla cuyas acciones podrías hacer tú, y sigue actuando como tú: si pierdes un permiso que necesita una acción, esa acción falla. Cambiar una regla te hace su propietario.

Cada vez que una regla reacciona, Kampus lo registra: con éxito, fallida con el motivo, u omitida cuando sus condiciones no se cumplían. Una acción fallida no se reintenta, y las anteriores quedan hechas. Una regla no puede reaccionar a lo que hacen sus propias acciones, y las cadenas de reglas se detienen tras cinco pasos. Desactiva una regla para conservarla sin que se ejecute.

## Paquetes

Un paquete copia personalización de un ámbito a otro, o a otro campus. Con `customise.package.manage` exportas lo que un ámbito fija por sí mismo, de los tipos que elijas: términos, funciones, campos (sin sus valores), disposiciones, menús, el tema y las reglas. Lo que el ámbito toma de arriba no se exporta.

Importar va en dos pasos. Primero Kampus lee el paquete y comprueba cada elemento contra el ámbito de destino: que las partes de Kampus de ahí lo declaran, que nada de arriba lo bloquea y que tienes el permiso de cada tipo. Lo que necesita algo que este campus no tiene, como una parte de Kampus o un menú, se enumera con lo que le falta, y el resto se puede aplicar sin ello. Muestra las diferencias, lo que añade y lo que cambia, con el valor anterior. Nada cambia hasta que lo aplicas; entonces se escribe todo a la vez, o nada, y el historial lo muestra como un solo cambio. Un paquete se aplica una vez.

Una importación añade y cambia, nunca quita. Un campo conserva su tipo: un campo del mismo código con otro tipo se rechaza. Las reglas se emparejan por nombre, y pasas a ser su propietario. Un parámetro de regla que nombra un registro, como un grupo, sigue nombrando ese registro: revisa las reglas después de importarlas en otro curso.

## Permisos de personalización

| Permiso | Qué permite | Roles por defecto |
| --- | --- | --- |
| `customise.term.manage` | Renombrar las palabras de un ámbito | Administradores, Gestor, Profesor |
| `customise.flag.manage` | Activar o desactivar funciones | Administradores, Gestor |
| `customise.field.manage` | Añadir y borrar campos personalizados | Administradores, Gestor |
| `customise.field.view` | Ver los campos personalizados privados | Administradores, Gestor, Profesor, Profesor sin edición |
| `customise.field.edit` | Rellenar los campos personalizados de un curso | Administradores, Gestor, Profesor |
| `customise.layout.manage` | Disponer los widgets de las páginas | Administradores, Gestor, Profesor |
| `customise.menu.manage` | Fijar los menús | Administradores, Gestor |
| `customise.theme.manage` | Fijar el tema | Administradores, Gestor |
| `customise.rule.manage` | Escribir, cambiar y quitar reglas | Administradores, Gestor |
| `customise.package.manage` | Exportar la personalización de un ámbito e importar paquetes | Administradores, Gestor |
