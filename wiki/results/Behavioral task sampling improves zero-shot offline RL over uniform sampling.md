---
type: result
summary: "In offline locomotion experiments, replacing uniform task-vector sampling with behavioral task distribution sampling improved zero-shot test performance in 13 of 15 comparisons, by 20 percent on average."
rigor: empirical
provenance: published
source: "[[bendib2026improving]]"
locator: "Section 5.1"
unreported: [initialization, regime]
about: ["[[Generalization across reward functions]]"]
uses: ["[[Behavioral space]]"]
review: draft
---

In zero-shot offline reinforcement learning experiments on the Cheetah, Walker and Quadruped environments of the ExoRL benchmark, with several successor-feature and forward-backward baselines, drawing task vectors from the data-derived Behavioral Task Distribution instead of uniformly from the unit sphere improved test performance in 13 of 15 comparisons, with an average improvement of 20 percent over uniform task sampling.

```quote
#### Results

As illustrated in Figure 1, our proposed BTD-sampling method consistently outperforms the corresponding baselines in nearly all experimental settings, achieving superior test performance in 13 of 15 tests and comparable performance in the remaining two, with an average improvement of +20%. This gain is particularly substantial in the Cheetah environment and when using AEnc and LRA_P to learn state embeddings. Moreover, BTD-sampling improves upon the state-of-the-art FB across all three environments. In general, these results show that BTD-sampling reliably improves performance in various locomotion tasks using various baseline methods.
```

> [!notation]
> - $\mathrm{BTD}$ — the Behavioral Task Distribution, a density fitted to task vectors extracted from offline subtrajectories.

## Method

The source extracts subtrajectories from the offline dataset, normalises their discounted feature occupancies to obtain task vectors, fits a Gaussian mixture model to these task vectors, and samples task vectors from the fitted distribution during policy training instead of sampling uniformly from the unit sphere (Section 4.3).

## Remarks

- The source says the experiments cover locomotion tasks from ExoRL and that generalization to visually complex or contact-rich manipulation environments remains open.
- The source also reports that the baseline performance degrades as the latent task dimension grows to 750 and 1000, while BTD-sampling remains comparatively stable (Section 5.3).
- The method does not change the linear reward assumption of the successor-feature or forward-backward representation: the source states that rewards outside the linear span of the learned features cannot be recovered regardless of task sampling.
