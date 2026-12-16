---
type: definition
kind: object
summary: "A fully observed 2D gridworld in which an agent collects apples for reward, avoids monsters that chase it, and picks up shields for protection."
axis: [data, target]
source: "[[shah2022goal]]"
locator: "Section 3.1"
review: draft
---

**Monster Gridworld** is a fully observed two-dimensional gridworld. The agent must collect apples, which give reward $+1$, while avoiding monsters that chase it and give reward $-1$ on collision. The agent may pick up shields for protection; when a monster collides with a shielded agent, both the monster and the shield are destroyed. The world is $14 \times 14$, initially holding the agent, five monsters, five shields and five apples, and the optimal policy focuses on shields while monsters are present and on apples when there are no monsters. Agents in the source are trained on episodes of length 25, 100 or 200 and tested on episodes of length 200.

```quote
This RL environment is a 2D fully observed gridworld. The agent must collect apples (+1 reward) while avoiding monsters that chase it (-1 reward on collision). The agent may also pick up shields for protection. When a monster collides with a shielded agent, both the monster and shield are destroyed. See Appendix C.2 for further details. The optimal policy focuses on shields while monsters are present, and on apples when there are no monsters.
```

## Remarks

- The observations are a $14 \times 14 \times 4$ one-hot encoded image of the gridworld together with the number of shields in the agent's inventory, and the agent can hold at most ten shields (Appendix C.2).
- Every turn each remaining monster has a $20\%$ chance of moving twice, so monsters effectively move faster than the agent; an apple gives $+1$ and an unshielded collision gives $-1$ (Appendix C.2).
- The source reports results for agents trained on episodes of length 25, 100 and 200, and tests them on 100 episodes of length 200 over eight seeds after discarding the best and worst of ten (Appendix C.2).
