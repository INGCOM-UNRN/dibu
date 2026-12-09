[Manual](../README.md)

# Control de procesos

Los temas de una asignatura de control: modelado con diagramas de bloques, respuesta
temporal, análisis en frecuencia, el plano s y la automatización. dibu simula la respuesta,
evalúa la respuesta en frecuencia y calcula raíces y márgenes, así que el dibujo coincide con
la teoría.

15 tipos, en 5 grupos. Crate: `dibu-control`.

## [Modelado](modelado/README.md)

Diagramas de bloques con realimentación, perturbaciones y lazos en cascada.

- [`block_diagram`](modelado/block_diagram.md): Diagrama de bloques. Lazos de control con realimentación, varias entradas y perturbaciones, y lazos en cascada.

## [Respuesta temporal](respuesta/README.md)

La salida de un sistema ante escalón, rampa o impulso, con sus parámetros.

- [`time_response`](respuesta/time_response.md): Respuesta temporal. La salida de un sistema ante escalón, rampa o impulso, con sobrepico, tiempos y constantes.

## [Respuesta en frecuencia](frecuencia/README.md)

Diagramas de Bode y de Nyquist, con márgenes de estabilidad.

- [`bode`](frecuencia/bode.md): Diagrama de Bode. Magnitud y fase en frecuencia, con asíntotas y márgenes de estabilidad.
- [`nyquist`](frecuencia/nyquist.md): Diagrama de Nyquist. La curva de Nyquist del lazo abierto, con el círculo unitario y las ω negativas.

## [Plano s](plano-s/README.md)

Polos y ceros, y lugar de las raíces.

- [`pole_zero`](plano-s/pole_zero.md): Polos y ceros. Los polos y ceros de un sistema en el plano s.
- [`root_locus`](plano-s/root_locus.md): Lugar de las raíces. El lugar de las raíces con asíntotas, cruce con el eje imaginario y ganancias marcadas.

## [Instrumentación, automatización y seguridad](automatizacion/README.md)

P&ID con símbolos ISA-5.1, PLC, GRAFCET, matrices causa-efecto, lazos ISA-5.4, unifilares eléctricos, árboles de fallas/ataque y segmentación Purdue / IEC 62443.

- [`instrumentation`](automatizacion/instrumentation.md): P&ID. Diagramas de instrumentación con símbolos ISA-5.1.
- [`ladder`](automatizacion/ladder.md): Diagrama escalera. Programas de PLC en lenguaje escalera, con contactos, bobinas, temporizadores y contadores.
- [`grafcet`](automatizacion/grafcet.md): GRAFCET. Etapas, transiciones y divergencias en O y en Y.
- [`cause_effect`](automatizacion/cause_effect.md): Matriz Causa-Efecto. Enclavamientos de seguridad ESD / F&G (IEC 61511) con encabezados rotados y modo ejercicio.
- [`loop_diagram`](automatizacion/loop_diagram.md): Diagrama de Lazo. Diagramas de lazo ISA-5.4 con columnas por zona física, borneras y cableado.
- [`single_line`](automatizacion/single_line.md): Diagrama Unifilar Eléctrico. Esquema unifilar IEC 60617 con barras, transformadores, interruptores, motores y UPS.
- [`fault_tree`](automatizacion/fault_tree.md): Árbol de Fallas (FTA) y de Eventos (ETA). Análisis probabilístico de confiabilidad y seguridad (FTA con MCS y probabilidad tope; ETA con barreras).
- [`attack_tree`](automatizacion/attack_tree.md): Árbol de Ataque. Modelado de amenazas OT/IT con compuertas AND/OR, costo/probabilidad y ruta crítica.
- [`ics_zone`](automatizacion/ics_zone.md): Segmentación Purdue / IEC 62443. Zonas OT/IT por niveles Purdue (0–5 y DMZ), conductos con firewall y auditoría de aislamiento.
