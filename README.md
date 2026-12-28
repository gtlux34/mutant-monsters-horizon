# Mutant Monsters para Horizon

Port não oficial do [Mutant Monsters](https://github.com/Fuzss/mutant-monsters) para Horizon Nightly `a397cae` (Minecraft 26.4.1), baseado na versão original 26.4.2. Implementado em Rust e WebAssembly.

**Estado: prévia de desenvolvimento.** Não é uma versão completa nem indicada para mundos de produção. O aparecimento natural dos mutantes permanece desativado enquanto a compatibilidade é validada.

## O que já funciona

| Recurso | Estado |
|---|---|
| Zumbi Mutante | Modelo original, movimentação, três ressurreições, persistência e morte definitiva |
| Ataques do Zumbi | Onda sísmica, rugido com invocação de zumbis e arremesso; testes reais contra aldeões e jogador local |
| Martelo do Hulk | Drop único, durabilidade, atributos e onda sísmica com cooldown; teste em sobrevivência |
| Creeper Mutante | Modelo original, combate corpo a corpo, cura por explosões, estado carregado por raio e imunidade a fogo |
| Demais mutantes | Em desenvolvimento |

A aparência e as animações já implementadas foram comparadas localmente com o mod Java original. Ainda faltam detalhes de efeitos visuais, comportamento de terreno, habilidades e drops de outros mutantes, além de validação multiplayer e desempenho. A camada elétrica do Creeper está em desenvolvimento.

## Desenvolvimento

Veja [BUILD.md](BUILD.md), [plano de desenvolvimento](docs/ROADMAP.md) e [NOTICE](NOTICE). O SDK está fixado no commit `a397caeaceaf33013856fcc42e439022effa5edb`.

## Licença e recursos

O código é AGPL-3.0-or-later, conforme o upstream. Texturas, modelos e sons do mod original possuem licença separada de todos os direitos reservados e **não são distribuídos neste repositório**. O manifesto usa referências externas ao JAR original, que deve ser obtido pelo jogador por meio da distribuição oficial e verificado pelo SHA-512. Veja [NOTICE](NOTICE) e [aviso de licença de recursos](docs/UPSTREAM-ASSET-LICENSE.txt).

Créditos a shcott21, Chumbanotz, Fuzs e tdstress pelo projeto original. Este port não é afiliado nem endossado por eles.
