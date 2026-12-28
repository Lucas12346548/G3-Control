# Cambios

<!--
Versión en español de CHANGEMENTS.md: mismas versiones, mismas categorías, mismo número de líneas.
-->

## Version 3.7
### Novedades
- **Tres idiomas**: francés, inglés y español. G3 Control usa el idioma de Windows y, si no, el francés.
- **Apartado Idioma**: en Ajustes, ves el idioma en uso, eliges otro o vuelves al de Windows. El cambio es inmediato.
- **Instalador**: también se muestra en los tres idiomas.
### Interfaz
- **Título de la ventana**: "G3 Control · Mix", el mismo en todos los idiomas.

La mesa, los faders, los comandos USB y tus ajustes guardados no cambian.

## Version 3.6
### Novedades
- **Ventana de novedades**: después de una actualización, se abre una vez y explica qué cambia.
- **Historial de cambios**: en Ajustes, apartado Actualizaciones, puedes leer las notas de cada versión, incluso sin Internet.
### Mejoras
- **Rastro de un fallo**: el motivo queda escrito en el archivo journal_hid.txt.
### Correcciones
- **Menú junto al reloj**: dice "Silenciar sonidos", como el resto del programa.
### Rendimiento
- **Ventana abierta pero no activa**: cuando estás en otra ventana, G3 lee la mesa y los volúmenes con menos frecuencia.
- **Discord**: el estado de Discord solo se comprueba en la página Soundboard, que es la que lo muestra.
### Interfaz
- **Animaciones al hacer clic**: un anillo sale del botón, de la pista silenciada o del pad que empieza, y se desvanece.
- **Cambio de página**: una línea de luz recorre la parte baja de la cabecera.

La mesa, los faders, los comandos USB y tus ajustes guardados no cambian.

## Version 3.5
### Rendimiento
- **Un solo redibujado por página**: cambiar de página redibuja la ventana una sola vez, en lugar de unas diez como antes.
- **Presentación inicial**: ya no se redibuja sin parar.
### Interfaz
- **Animaciones estilo Apple retiradas**: ya no hay muelles, páginas ni bloques deslizantes, anillos ni ecualizador en los pads.
- **Nuevas animaciones ligeras**: la píldora de las pestañas, los interruptores y el paso del ratón. Solo se mueve el elemento pequeño que tocas.
- **Tema y foto de la mesa**: cambian de golpe, sin fundido.

La mesa, los faders, los comandos USB y tus ajustes guardados no cambian.

## Version 3.4
### Rendimiento
- **Dibujo el doble de rápido**: durante los cambios de página y las animaciones (medido: 12,9 ms y luego 6,4 ms por imagen).
- **Fondo calculado una vez**: después se copia. La ventana abierta ocupa unos 3 MB más, que se liberan al cerrarla.
### Interfaz
- **Cambio de página**: los bloques se deslizan y solo el texto aparece con fundido.

La mesa, los faders, los comandos USB y tus ajustes guardados no cambian.

## Version 3.3
### Rendimiento
- **Niveles de sonido**: un nivel que se mueve solo redibuja la página que lo muestra, 15 veces por segundo como máximo, y 2 veces por segundo cuando la ventana no está activa.
- **Memoria liberada**: también cuando la ventana sigue abierta sin usarse (inactiva, u 8 segundos sin ratón ni teclado).
### Correcciones
- **Cambio de página**: se acabó la página vacía durante una imagen, todos los bloques llegan juntos.
- **Paso del ratón**: se acabaron los rebotes y el texto que tiembla.
- **Pestañas y ajustes**: sus nombres se siguen leyendo mientras la píldora se desliza.

La mesa, los faders, los comandos USB y tus ajustes guardados no cambian.

## Version 3.2
### Mejoras
- **Página Soundboard rehecha**: tres tarjetas con su título, pads de color más grandes, deslizadores y listas más legibles.
- **Menú junto al reloj**: más sencillo y sin los efectos que fallaban. La parte de Luces sigue en la página RGB.
### Correcciones
- **Volumen de tu voz**: la pista de tu micro muestra el mismo número que la página Soundboard.
- **Nombres de sonidos**: los nombres demasiado largos caben en una línea.
### Interfaz
- **Animaciones con muelle**: arrancan rápido, se posan con suavidad y siguen tu ratón sin tirones. Se quitan las ondas y los reflejos.

La mesa, los faders, los comandos USB y tus ajustes guardados no cambian.

## Version 3.1
### Novedades
- **17 temas nuevos**: 23 en total, con Neón, Cyberpunk, Lava, Océano, Oro, Galaxia, Matrix y otros.
### Interfaz
- **Cabecera y botones**: cada tema tiene su degradado y un fondo con toques de luz.
- **Cambio de página**: los bloques llegan uno tras otro, desde el lado de la página elegida.
- **Clic y paso del ratón**: una onda sale del botón pulsado, los botones señalados se elevan con un halo.
- **Mute y pads**: Mute lanza un anillo rojo, un pad que suena brilla y muestra un pequeño ecualizador.

La mesa, los faders, los comandos USB y tus ajustes guardados no cambian.

## Version 3.0
### Novedades
- **Página RGB en 3D**: la mesa (vista 3D o desde arriba) cambia con tus ajustes. Pestañas Anillo, Pads, Mute, Mix y Teclas.
- **Tema G3**: con los colores del logo, elegido por defecto. El tema Medianoche se sustituye por Oscuro.
### Mejoras
- **Página Mezcla**: las 4 pistas, su volumen, su Mute, los 4 pads, Ruido y Monitor en el mismo sitio.
- **Ajustes ordenados**: en 5 categorías, Inicio, Apariencia, Mesa G3, Actualizaciones y Uso del PC.
### Rendimiento
- **Ningún redibujado en reposo**: medido en Windows Server 2025 sin mesa, ventana cerrada 0,7 MB y 0 % de procesador.
### Interfaz
- **Interfaz totalmente nueva**: con los colores del logo y animaciones cortas.

La mesa, los faders, los comandos USB y tus ajustes guardados no cambian.

## Version 2.7
### Mejoras
- **Volumen del micro**: G3 frena los picos de tu voz y pone el cable virtual al 100 %. En la prueba, una voz floja sale unas 8 veces más fuerte al 970 % que al 100 %.
- **Nivel que recibe Discord**: una barra bajo el volumen del micro. G3 avisa si Discord escucha tu micro en lugar del cable.
### Rendimiento
- **Ventana cerrada, voz activada**: alrededor de un 40 % menos de procesador y 0,7 MB de memoria de media (medido en Windows Server 2025 sin mesa).

La mesa, los faders y los comandos USB no cambian.

## Version 2.6
### Novedades
- **Menú junto al reloj**: con clic derecho, los cuatro sonidos, el silencio de las pistas, las luces, el modo juego y la actualización.
- **Presentación inicial**: en la primera instalación, con la elección del tema y un botón "Saltar".
- **Seis temas**: Oscuro, Medianoche, Violeta, Claro, Sakura, Menta.
- **Modo juego**: un juego a pantalla completa en la misma pantalla cierra la ventana de G3.
### Rendimiento
- **Memoria sin ventana**: menos de 1 MB (medido en Windows Server 2025 sin mesa).

La mesa, los faders y los comandos USB no cambian.

## Version 2.5
### Novedades
- **Botón de enlace en cada pista**: envía el sonido de la pista a tu micro por el cable virtual. Sigue el volumen de la pista y se corta con Mute.

La mesa, los faders y los comandos USB no cambian. Probado en Windows Server 2025.

## Version 2.4
### Mejoras
- **Páginas Soundboard y Ajustes**: están rehechas. "Silenciar el soundboard" ahora se llama "Silenciar sonidos".
### Rendimiento
- **Memoria**: con la ventana cerrada, el programa devuelve su memoria a Windows.

La mesa, los faders y los comandos USB no cambian.

## Version 2.3
### Novedades
- **Actualización automática activada**: esta versión está firmada. Instálala a mano una vez y las siguientes se ofrecen dentro del programa.

## Version 2.2
### Novedades
- **Actualización automática**: aparece un botón "Instalar" cuando sale una versión. El programa descarga, comprueba la firma, instala y se vuelve a abrir.

La mesa, los faders y los comandos USB no cambian.

## Version 2.1
### Novedades
- **Perfil en un archivo**: "Exportar" crea MonG3.g3profil (ajustes, luces, volumen del micro, sonidos) para copiarlo en una memoria USB. "Importar" lo recupera en otro PC.
### Correcciones
- **Sonido borrado del PC**: ya no impide exportar el resto.
### Rendimiento
- **Memoria**: con la ventana cerrada, la lista de aplicaciones solo se vuelve a leer cuando Windows avisa de un sonido nuevo, o una vez por minuto.

Los comandos USB no cambian.

## Version 2.0
### Mejoras
- **Volumen del micro hasta 1000 %**: antes 150 %. Actúa sobre la voz enviada a Discord por el cable virtual. Una voz muy forzada puede saturar.

Los comandos USB no cambian.

## Version 1.99
### Novedades
- **Micro a elegir en una pista**: el fader ajusta su volumen y el botón Mute lo corta, en pantalla y en la mesa.
### Correcciones
- **Micro quitado**: un micro quitado de una pista silenciada recupera su sonido.
- **Sonido en curso**: ya no se corta cuando el programa vuelve a intentar abrir el micro.
- **Mesa o micro desconectado**: el sonido se vuelve a abrir solo.
- **Iniciar con Windows**: la casilla del menú junto al reloj sigue el ajuste de la ventana.
- **Registro de memoria**: vuelve a empezar cuando se llena en lugar de pararse.
- **Perfil protegido**: ya no puede quedar escrito a medias si el PC se apaga.
- **Botón Quitar**: también para el sonido del pad.
### Rendimiento
- **Memoria**: los objetos de audio de Windows se conservan y la lista de dispositivos solo se vuelve a leer cuando cambia un aparato.

Los comandos USB no cambian.

## Version 1.98
### Novedades
- **Ninguna tecla**: el menú de teclas de cada pad la ofrece. El pad sigue funcionando en pantalla y en la mesa.

Los comandos USB no cambian.

## Version 1.97
### Novedades
- **Parar un sonido**: una segunda pulsación en un pad mientras suena para su sonido. Los demás pads siguen.

Los comandos USB no cambian. Pulsación en la mesa NO probada.

## Version 1.96
### Novedades
- **Color de los pads en la mesa**: se muestra el color elegido, con los 8 colores de la G3.

Los demás comandos USB no cambian, Mute incluido. Colores en la mesa NO probados: comprobar en la G3.

## Version 1.95
### Correcciones
- **Cable virtual reconocido**: también cuando Windows lo llama "Speakers (VB-Audio Virtual Cable)".
- **Salida de sonido**: si el cable es la salida de sonido de Windows, G3 Control vuelve a poner los auriculares.
- **Mis auriculares**: la lista ya no ofrece el cable. La primera vez, la voz y el monitor se activan.

Los comandos USB no cambian. Cambio de dispositivos predeterminados NO probado en Windows.

## Version 1.94
### Novedades
- **Soundboard automático**: cuando está el cable, el micro y los auriculares se eligen solos y la voz se mezcla.
- **Micro predeterminado**: el cable pasa a ser el micro de Windows mientras G3 Control está abierto. Al salir vuelve el micro real.
### Mejoras
- **Aviso de micro bloqueado**: un mensaje claro cuando Windows bloquea el acceso al micro.

Los comandos USB no cambian. Cambio del micro predeterminado NO probado en Windows.

## Version 1.93
### Interfaz
- **Logo nuevo**: archivo, ventana, barra de tareas, junto al reloj, menú e instalador.
- **Colores en azul**: en el programa y el instalador.

Los comandos USB no cambian.

## Version 1.92
### Mejoras
- **Cable virtual con el instalador**: VB-CABLE se instala a la vez que G3 Control, si falta. Hace falta Internet y reiniciar.

Los comandos USB no cambian. Instalación de VB-CABLE NO probada en Windows.

## Version 1.91
### Novedades
- **Instalar el cable virtual**: un botón de la página Soundboard descarga VB-CABLE del sitio oficial e inicia su instalación.
### Mejoras
- **Elección del micro**: activa "Mezclar mi voz". El cable no aparece en la lista de micros.

Los comandos USB no cambian. Descarga e instalación NO probadas en Windows.

## Version 1.90
### Novedades
- **Reducir animaciones**: una opción en Ajustes.
### Mejoras
- **Pad vacío**: un clic abre la elección del sonido.
- **Barra de tareas**: al minimizar la ventana se queda en la barra de tareas.
### Rendimiento
- **Nuevo motor de dibujo**: dibuja con el procesador y solo redibuja las zonas que cambian.
- **Ventana cerrada**: se destruye cuando la aplicación va junto al reloj.
### Interfaz
- **Interfaz nueva**: iconos reales de las apps, Mute rojo con micro tachado, ayudas en francés.
- **Animaciones**: fader, nivel de sonido, botones, pads y cambio de página.

Probado en Wine (Linux), NO probado en Windows ni en la G3.

## Version 1.80
### Novedades
- **Luz de Mute**: activada por defecto, pista por pista.
### Correcciones
- **Color de los botones activos**: con "Azul" elegido, las pistas activas se encendían en rojo.

No probado en la mesa ni en Windows.

## Version 1.70
### Mejoras
- **Diagnóstico de luces**: guiado en Ajustes, en 6 pasos, con el resultado en journal_hid.txt. Las luces vienen desactivadas.
### Rendimiento
- **Memoria**: al minimizar la ventana se libera la interfaz, como con el botón cerrar.

Compilado, NO probado en Windows ni en la G3.
