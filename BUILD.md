# Compilando Mutant Monsters Horizon

Este port usa o SDK de Horizon Nightly `a397caeaceaf33013856fcc42e439022effa5edb`, com Rust 1.99.1 (edição 2024). Consulte a [documentação do Horizon](https://playhorizon.dev/docs/make-a-mod) para instalar o SDK e o compilador compatíveis.

Com o SDK fixado disponível sob `.horizon/sdk/api`, execute:

```sh
cargo test --lib --locked
cargo horizon-mod build --wasm
```

A versão de desenvolvimento é carregada em ambiente de teste no Horizon. Compiladores/empacotadores anteriores podem rejeitar campos mais recentes do SDK; utilize a versão fixada. A distribuição de desenvolvimento não contém as artes do original. O manifesto requer o JAR oficial da versão 26.4.2, identificado pelo hash SHA-512, via mecanismo de recursos externos do Horizon. Não modifique nem redistribua esse JAR.

O port está incompleto; não instale em mundos importantes até a validação.
