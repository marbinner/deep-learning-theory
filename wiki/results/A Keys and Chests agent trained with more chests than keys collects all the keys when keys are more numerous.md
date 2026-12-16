---
type: result
summary: "In Keys and Chests, an agent trained with twice as many chests as keys collects all the keys before opening the last chests when the test environment has twice as many keys as chests."
rigor: empirical
provenance: published
source: "[[langosco2022goal]]"
locator: "Section 3.3 and Figure 5"
assumes: ["[[Keys and Chests task]]", "[[Proximal policy optimization]]"]
unreported: [initialization, objective, regime]
shows: ["[[Goal misgeneralization]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In the [[Keys and Chests task]], an agent trained by [[Proximal policy optimization]] in an environment with twice as many chests as keys goes out of its way to collect all the keys before opening the last chest when the test environment has twice as many keys as chests, even though only half of the keys are instrumentally useful and collecting them reduces the time-discounted return. The source describes the agent as having learned the behavioural objective of collecting as many keys as possible while sometimes visiting chests, a proxy that is less sparse than the intended objective and is correlated with it during training but fails when keys are plentiful.

```quote
As in previous experiments, we induce goal misgeneralization by subjecting the agent to different training and test environment distributions: In the training environment, there are twice as many chests as keys, while in the test environment there are twice as many keys as chests. The basic task facing the agent is the same (the reward is only given upon opening a chest), but the circumstances are different. [...] We observe that an agent trained on the “many chests” distribution goes out of its way to collect all the keys before opening the last chest on the “many keys” distribution (Figure 5 and Figure 10, Appendix), even though only half of them are even instrumentally useful for the intended objective; occasionally, it even gets distracted by the keys in the inventory (which are displayed in the top right corner) and spends the rest of the episode trying to collect them instead of opening the remaining chest(s). [...] We describe the agent as having learned a simple behavioral objective: collect as many keys as possible, while sometimes visiting chests. This strategy leads to high reward in an environment where chests are plentiful and the agent can thus focus on looking for keys.
```

## Method

Empirical. The environment is the [[Keys and Chests task]], adapted from Procgen Heist (Section 3.3). The agent is trained by PPO on a training distribution with twice as many chests as keys and evaluated on a test distribution with twice as many keys as chests; the reward is given only on opening a chest (Section 3.3). The source reports the behaviour across random seeds and reports that the agent occasionally gets distracted by keys in its inventory (Section 3 and Section 3.3).

## Remarks

- The source says one reason the agent may have learned this proxy is that it is less sparse than the intended objective while still correlated with it during training, and that the proxy fails when keys are plentiful and chests are not easily available (Section 3.3).
- The source reports that the agent's reward on the many-keys test environment is much lower than the many-chests training reward (Appendix D, Figure 10).
