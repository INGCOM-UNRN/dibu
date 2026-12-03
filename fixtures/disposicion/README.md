# Fixtures de la disposición automática

Un archivo sin posiciones (`*_completo.yaml`: todo lo ubica el algoritmo) y otro con
posiciones parciales (`*_parcial.yaml`: lo que tiene `at`, `from` con `angle`, `center` o los
extremos `[x, y]` de las líneas queda fijo y lo demás se acomoda alrededor) para cada tipo con
disposición automática: `process`, `instrumentation` y `molecule`.

## Validación automática

`cargo test -p dibu-cli --test disposicion` comprueba, en cada bloque:

- las piezas (o los átomos) no se superponen, también con `--reset` en `process`;
- las posiciones dadas no se mueven, y en un parcial hay algo dado y algo automático;
- en `instrumentation`, lo automático queda dentro de la hoja (coordenadas positivas);
- en `molecule`, los enlaces con un extremo automático miden 1 (o el `length` del `from`);

y en cada archivo, que `dibu layout --write` escribe las posiciones, que una segunda pasada no
tiene nada que escribir y que el dibujo con las posiciones escritas es el mismo (a menos de un
píxel, por el redondeo).

## Validación a ojo

```bash
dibu render fixtures/disposicion/process_parcial.yaml -o /tmp/disposicion
dibu layout fixtures/disposicion/molecule_completo.yaml   # qué escribiría, sin tocar el archivo
```

Un bloque nuevo va en el archivo que corresponda (con `id`, que es el nombre del SVG); la
prueba lo toma solo.
