---
type: result
summary: "On AIME24, when sequential scaling is prompted for up to 512 steps, 12 of 30 responses exceed the context window, while parallel majority voting or REBASE on the sequentially scaled model scales better or continues beyond that limit."
rigor: empirical
provenance: published
source: "[[muennighoff2025s1]]"
locator: "Section 6.2, Figure 7; Appendix E"
assumes: ["[[Pass-fail problems]]", "[[AIME24 evaluation problems]]", "[[Sequential test-time scaling]]", "[[Majority voting]]", "[[AIME24 evaluations up to 512 sequential steps and 64 parallel samples]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Test-time compute scaling]]", "[[Depth versus breadth of reasoning]]"]
review: draft
---

On AIME24, the paper scales its sequentially trained model by prompting it to use up to 32, 64, 256 and 512 steps, and compares against two parallel methods that aggregate 16 trajectories from the same model: [[Majority voting]], and tree search with REBASE scored by a process reward model. Augmenting the model with REBASE scales better than majority voting and even than sequential scaling in this setting. When prompted for up to 512 steps, 12 of the 30 evaluation questions produce a response that exceeds the context window, causing a large drop in accuracy. The paper concludes that the parallel methods complement sequential scaling and offer a way to scale beyond fixed context windows.

```quote
Parallel scaling offers one solution to the limits of sequential scaling, thus we augment our sequentially scaled model with two methods: [...] As shown in Figure 7, augmenting our model with REBASE scales better than majority voting, and even sequential scaling in this scenario. However, REBASE requires an additional forward pass at each step for the reward model adding some computation overhead. For sequential scaling, when prompted to use up to 512 steps, for 12 out of the 30 evaluation questions the model generates a response that exceeds the context window leading to a large performance drop. Overall, we find that these parallel scaling methods complement sequential scaling thus they offer an avenue for scaling test-time compute even further; beyond fixed context windows.
```

## Method

All metrics are averaged over the 30 questions of AIME24. The sequential model is prompted to use up to 32, 64, 256 or 512 steps. Majority voting and REBASE each aggregate 16 parallel trajectories. The average thinking-token count reported for REBASE does not include the extra forward pass of the reward model at each step (Figure 7 caption; Section 6.2). Appendix E reports that the model used for Figure 7 is a model with step-conditional control trained on an earlier version of the data and using an earlier version of the evaluation codebase.

## Remarks

- The context-window failure is reported for the sequential model at the 512-step setting: 12 of 30 questions exceed the window and accuracy drops substantially (Section 6.2).
- REBASE adds a reward-model forward pass at each step, which the reported average thinking tokens do not count, so its comparison with sequential scaling is not a pure token-for-token match.
- The majority voting and REBASE results aggregate 16 trajectories rather than the 64 samples used in the earlier comparison of Figure 4.
