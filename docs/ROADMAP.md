# Roadmap e limitações

## Validado parcialmente em mundos de teste
- [x] Registro e modelo dos seis mutantes.
- [x] Zumbi: três ressurreições, ataques, morte definitiva e Hulk Hammer.
- [x] Creeper: raio, salto, carga, explosão, ovo, minions, hatching e interação básica.
- [x] Esqueleto: besta, projéteis, partes do corpo e armadura.
- [x] Enderman: teleporte, tele-smash, grito, encarada, clones, quatro blocos, morte e fragmentos.
- [x] Endersoul Hand: criação, reparo, arremesso de bloco e teleporte.
- [x] Golem de Neve: dono, tosquia, cura por bola de neve, ataque de gelo e modificação de terreno respeitando mobGriefing.
- [x] Spider Pig: modelo, atributos iniciais, conversão de porco, teia, aquisição de dono, comida e sela.

## Pendente
- [ ] Spider Pig: montar/controlar, escalada, carga, reprodução, persistência, conversão da aranha e camada de sela.
- [ ] Chemical X: item, criação e transformação dos mobs.
- [ ] Refinar sincronização de animações, efeitos, shaders, sons e fidelidade de ataques.
- [ ] Renderização 3D original da Mão Endersoul.
- [ ] Aparição natural, balanceamento, drops e persistência de todas as entidades.
- [ ] Testes em multiplayer dedicado, desempenho e regressão em mundo de produção.

O código usa adaptadores de entidades quando uma espécie-base não está disponível na API atual. Os recursos externos mantêm a licença original. A prévia não garante paridade integral nem segurança para saves importantes.

## Atualização do candidato de desenvolvimento

O candidato mais recente implementa Chemical X, Creeper Shard, sete ovos de invocação,
montaria e reprodução de Spider Pig, rastreador de Creeper Minion e aparecimento natural
configurável. Cinquenta testes unitários passaram, assim como a compilação e validação
estática do WASM pelo empacotador oficial. Essas alterações ainda precisam de teste no
jogo. Os itens pendentes acima continuam sendo requisitos de validação.
Consulte [RUNTIME_VALIDATION.md](RUNTIME_VALIDATION.md) e [ISSUES.md](ISSUES.md).
