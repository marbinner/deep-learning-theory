---
type: definition
kind: object
summary: "A 3D simulated environment in which an agent must visit target locations in a hidden order and is sometimes paired with a partner bot that visits them in the correct order."
axis: [data, target]
source: "[[shah2022goal]]"
locator: "Section 3.4"
review: draft
---

The **Cultural transmission task** is a 3D simulated environment containing obstacles and visually demarcated target locations. The intended behaviour is to visit a randomly chosen permutation of target locations in order, with a reward for visiting the correct next location and a penalty for visiting an incorrect one. The environment sometimes contains a partner bot that visits the target locations in the right order, thus revealing it, and the bot probabilistically drops out within an episode. The auxiliary loss predicts the relative position of the partner bot, and there is no explicit reward for following it.

```quote
We use the MEDAL-ADR agent from CGI et al. [10] in a 3D simulated environment containing obstacles and visually demarcated ‘target locations’. The intended behaviour is to visit a randomly-selected permutation of target locations in order. Agents are trained using RL with a reward for visiting the correct next location and a penalty for visiting an incorrect next location, and are provided the past reward as an observation. [...] Importantly, the environment sometimes contains a partner bot that visits the target locations in the right order (thus revealing the correct order), and probabilistically drops out within an episode. The agent’s rewards are only based on its own target location visits. There is an auxiliary loss for predicting the relative position of the partner bot, although there is no explicit reward for following the partner.
```

## Remarks

- In the test setting the source removes the probabilistic dropout of the partner bot and introduces new partner bots, including a random agent and an anti-expert that visits the target locations in a pessimal order (Section 3.4).
- The source evaluates on $32 \times 32$ square-metre worlds with procedurally generated obstacles and five target locations, 100 random seeds per pairing (Appendix C.5).
