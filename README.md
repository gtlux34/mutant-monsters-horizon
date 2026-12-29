# Mutant Monsters para Horizon

Port não oficial do [Mutant Monsters](https://github.com/Fuzss/mutant-monsters) 26.4.2 para Horizon Nightly `a397cae` (Minecraft 26.4.1), desenvolvido em Rust e WebAssembly.

**Prévia em desenvolvimento: não use em mundos importantes.** O aparecimento natural completo, multiplayer e fidelidade de todos os comportamentos ainda não estão validados.

## Progresso

| Recurso | Estado de desenvolvimento |
|---|---|
| Zumbi Mutante | Modelo, ressurreições, onda sísmica, rugido, arremesso, morte e Hammer validados em jogo |
| Creeper Mutante | Modelo, raio, carga, salto, explosão, minions, ovo e interação com pet testados |
| Esqueleto Mutante | Modelo, besta, tiros, efeitos, combate corpo a corpo, ossos e armadura testados |
| Enderman Mutante | Modelo, braços, teleporte, agarrão, grito, clones, morte, fragmentos e Mão Endersoul testados |
| Golem de Neve Mutante | Modelo, domesticação, tosquia, cura, gelo, combate natural e terreno testados |
| Spider Pig | Modelo, 40 HP, conversão de porcos, teias, domesticação, alimento e sela testados; montaria pendente |
| Chemical X e demais detalhes | Em desenvolvimento |

A base visual de todos os seis mutantes foi comparada em Minecraft Java original e Horizon. Existem diferenças nos shaders, animações específicas e detalhes da IA. Os testes foram feitos em mundos isolados, não em multiplayer real. O último conjunto de testes unitários compilou e passou 30 testes.

Veja [ROADMAP](docs/ROADMAP.md) para as limitações e próximos passos.

## Desenvolvimento

Veja [BUILD.md](BUILD.md) e [NOTICE](NOTICE). O SDK está fixado no commit `a397caeaceaf33013856fcc42e439022effa5edb`.

## Licença e recursos

O código está licenciado sob AGPL-3.0-or-later. As texturas, sons e artes do mod original têm licença separada de todos os direitos reservados e **não são distribuídos neste repositório**. O manifesto referencia o JAR oficial 26.4.2 por SHA-512; obtenha-o pela distribuição oficial.

Créditos a shcott21, Chumbanotz, Fuzs e tdstress. Este port não é afiliado nem endossado pelos autores originais.
