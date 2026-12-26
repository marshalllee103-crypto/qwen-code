# Reglas del proyecto (transmutación a Rust)

- El modelo, por naturaleza/por defecto, programa en Rust y C++. Rust y C++ por mientras.
- C++ no se mete ahorita; será otra prueba más adelante.
- Todo lo que se pueda transformar a Rust se transmuta, menos los pesos de la IA: los pesos se mantienen intactos.
- Si algo no se puede transmutar directamente, se busca la manera; si literalmente no se puede, se conserva tal cual y se crea interfaz/comunicación con la parte en Rust.
- Supervisar e inspeccionar módulo por módulo, con cargo test antes de seguir al siguiente.
- Benchmark: hasta que esté completamente en Rust, completo. Después, cada quien en su servidor de 16 GB, misma tarea/prompt, recursos de sobra; cada quien programa su temporizador y se para al escupir la primera línea.

Cambio Franco: la copia programa en Rust y C++; la transmutación del sistema sigue en Rust.
