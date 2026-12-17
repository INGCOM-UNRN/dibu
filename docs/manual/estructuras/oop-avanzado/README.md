[Manual](../../README.md) › [Estructuras de datos y algoritmos](../README.md)

# OOP, JVM y estructuras avanzadas

Varianza de genéricos y PECS, tablas virtuales (vtable), grafos genéricos, tries, conjuntos disjuntos (Union-Find), tuberías de I/O con cierre inverso y gráficos de llamas.

| Tipo | Diagrama | Para qué |
| :--- | :--- | :--- |
| [`generics_variance`](generics_variance.md) | Varianza de genéricos | Invariancia, covarianza (`? extends T`), contravarianza (`? super T`), regla PECS y type erasure en Java. |
| [`vtable`](vtable.md) | Tabla de métodos virtuales (vtable) | Puntero `klass` desde una instancia en el heap hacia la vtable de su clase dinámica y despacho dinámico. |
| [`graph`](graph.md) | Grafo genérico | Grafos dirigidos o no dirigidos, ponderados o no, con estados de recorrido por nodo y arista. |
| [`trie`](trie.md) | Trie (árbol de prefijos) | Árbol de prefijos con aristas etiquetadas por carácter y marcas de fin de palabra. |
| [`disjoint_set`](disjoint_set.md) | Conjuntos disjuntos (Union-Find) | Bosque de conjuntos disjuntos con punteros al padre, rango y compresión de caminos. |
| [`io_pipeline`](io_pipeline.md) | Tubería de I/O (Decorator) | Encadenamiento de streams/decoradores y orden inverso de cierre (`try-with-resources`). |
| [`flame_graph`](flame_graph.md) | Gráfico de llamas (Flame Graph) | Distribución jerárquica de muestras de CPU por marco de pila. |
