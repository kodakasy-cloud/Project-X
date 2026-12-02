# REGRAS — fonte de verdade de gameplay

Status: **ATUAL** significa regra no código da fundação; **DECIDIDO** significa direção de design, não sistema pronto; **PENDENTE** significa decisão ainda não tomada. Não confundir intenção com código.

## Regras atuais

| Regra | Valor |
|---|---|
| Tempo | 1 hora real = 1 dia do jogo, relógio ancorado no Unix timestamp |
| Região | Vale inicial, id 1, 1280 × 896 unidades após refatoração |
| Spawn | (560, 450) se não houver posição válida |
| Movimento | 160 unidades/s; diagonal normalizada; raio 10; colisões AABB por eixo |
| Controles | WASD, setas, clique/toque direto e controles móveis |
| Ticks / snapshots | 20 TPS / 10 Hz |
| Entidades | Player, NPC, Creature, Object; 3 entidades de demonstração no mundo |
| Jogadores | 32 simultâneos configurados; uma entidade por conta |
| Persistência | Posição por conta; autosave de 10 segundos e salvamento final tentado |
| Conta | Username ASCII 3–24 caracteres, normalizado para minúsculas; papéis player/admin |
| Cadastro | Mínimo 8 caracteres, até 256 bytes, maiúscula, minúscula, número e pontuação ASCII |

A configuração ADM local herdada tem exceção explícita para senha fraca; não usar em produção. A política de login aceita credenciais existentes; não confundir cadastro com login.

## Direção de design decidida (a implementar)

- Criação de personagem separada da conta: nome próprio, raça disponível, origem, aparência. Raças desbloqueáveis.
- Sem classes fixas. Atributos evoluem com utilização. Magia rara.
- Combate manual em tempo real. PvP somente em regiões designadas. Morte implica perda de equipamento e recursos; detalhes de recuperação ainda a decidir.
- Economia mista de NPCs e jogadores, propriedades/casas. Valores, moedas, impostos e fórmulas ainda não definidos para este projeto.
- Sobrevivência: fome, sede, sono, temperatura. Frequências e consequências pendentes.
- Regiões conectadas, construídas manualmente. Pets seguem o jogador inicialmente; outros comportamentos serão posteriores.

## Decisões pendentes (não implementar por conta própria)

Nomes e quantidade de raças/origens, quantidade de slots de personagem, atributos e valores iniciais, fórmulas de XP, combate, cooldowns, inventário/peso, economia, loot, morte/respawn e permissões administrativas de gameplay. Registrar decisões aqui e em DECISOES.md antes de codificar. Não importar regras de jogos anteriores automaticamente.
