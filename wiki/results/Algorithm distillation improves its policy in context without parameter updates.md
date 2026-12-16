---
type: result
summary: A causal transformer trained by Algorithm Distillation improves its policy in context across episodes on bandit, grid and pixel tasks, without parameter updates, and is more data-efficient than its source RL algorithm.
rigor: empirical
provenance: published
source: "[[laskin2022incontext]]"
locator: "Abstract; Section 5 and Figure 4"
assumes: ["[[Learning histories from a source reinforcement learning algorithm]]", "[[Episodic tasks drawn from a task distribution]]", "[[Algorithm distillation]]", "[[In-context reinforcement learning without parameter updates]]", "[[Causal attention mask]]"]
shows: ["[[In-context improvement]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, regime]
review: draft
---

A causal transformer trained by [[Algorithm distillation]] on learning histories from a source reinforcement learning algorithm improves its policy in context across episodes on the paper's tasks, with fixed parameters. The evaluated tasks are an Adversarial Bandit with $10$ arms and $100$ trials, Dark Room and Dark Room (Hard), Dark Key-to-Door, and DMLab Watermaze; the source reports that the transformer in-context reinforcement learns in all of them while the expert-distillation baseline fails to explore and learn in context in most settings. It also reports that the learned in-context algorithm is more data-efficient than the distributed source algorithm whose histories it was trained on, while the source reaches slightly higher asymptotic performance. On the Adversarial Bandit with reversed reward parity at test time, the transformer solves out-of-distribution tasks that the baseline does not.

```quote
AD is consistently able to in-context reinforcement learn across all environments and is more data-efficient than the A3C (“Dark” environments) (Mnih et al., 2016) or DQN (Watermaze) (Mnih et al., 2013) source algorithm it distilled. We report the mean return $\pm$ 1 standard deviation over 5 training seeds with 20 test seeds each.
```

## Method

Empirical. The source collects learning histories by training a source algorithm on tasks drawn from a task distribution, then trains a causal transformer by negative log-likelihood action prediction on across-episodic subsequences (Sections 3.1–3.2). In the main experiments it distills an A3C source algorithm on Dark Room and Dark Key-to-Door ($2000$ histories) and a distributed DQN on DMLab Watermaze ($4000$ histories), and a UCB source algorithm on the Adversarial Bandit; it evaluates by letting the transformer interact with a sampled test task and fill its own context queue of the last $c$ transitions (Sections 4.3 and 5). Returns are averaged over $5$ training seeds and $20$ evaluation seeds. The source reports that the in-context transformer matches the meta-reinforcement-learning baseline's asymptotic performance on the Dark environments and approaches it within $13\%$ on Watermaze (Section 5).

## Remarks

- The finding is behavioural on these tasks and this architecture: it shows that the distilled forward pass improves the policy within its context, not that it implements any particular optimal algorithm.
- The source attributes the data-efficiency gain to distilling a distributed multi-actor source algorithm into one single-stream model; it also reports a gain when subsampling every tenth episode of a single-stream A3C history, but the source algorithm still attains slightly higher asymptotic return.
- The source does not report the initialization of the transformer or a condition on the regime beyond the task and context sizes it tried; those are listed under `unreported`.
- The source's claim that the learned algorithm improves its policy in context is formalized by [[In-context improvement]]; the context-size finding is separate ([[Multi-episode context is needed for Algorithm Distillation to learn in context]]).
