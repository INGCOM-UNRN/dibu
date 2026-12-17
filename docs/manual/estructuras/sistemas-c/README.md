[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md)

# Sistemas, memoria y concurrencia en C

Mapas de segmentos del proceso, asignador de heap y coalescing, operaciones bit a bit, flujos estándar y cursor FILE *, contratos y triples de Hoare, y cronogramas de concurrencia.

| Tipo | Diagrama | Para qué |
| :--- | :--- | :--- |
| [`memory_map`](memory_map.md) | Mapa de segmentos del proceso | Espacio de direcciones virtuales con segmentos, permisos, dirección de crecimiento y variante multihilo. |
| [`heap_allocator`](heap_allocator.md) | Asignador del heap | Bloques contiguos del heap con cabeceras, fragmentación, coalescing y desbordamientos. |
| [`bitwise_op`](bitwise_op.md) | Operaciones bit a bit | Alineación bit a bit de operandos (`&`, `\|`, `^`, `~`), desplazamientos (`<<`, `>>`) y bitmasks. |
| [`stream_io`](stream_io.md) | Flujos estándar y cursor FILE * | Descriptores `stdin`/`stdout`/`stderr`, redirecciones y posicionamiento con `fseek`/`ftell`. |
| [`contract_box`](contract_box.md) | Contratos y Triples de Hoare | Diseño por contrato, triples `{P} S {Q}`, preservación de invariantes de lazo y obligaciones cliente/proveedor. |
| [`concurrency_timeline`](concurrency_timeline.md) | Cronograma de concurrencia | Carriles de hilos, secciones críticas, bloqueos en condvar, barreras y data races. |
