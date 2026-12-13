---
type: definition
kind: procedure
family: rl-algorithm
summary: "A reward model trained to score each step of a chain-of-thought solution, so that a policy or a search can be optimized against the correctness of the steps rather than of the final answer."
axis: algorithm
source: "[[uesato2022solving]]"
locator: "Section 2.4"
approach:
on-policy:
value-function:
world-model:
trust-region:
baseline:
action-space: [discrete]
review: draft
---

A **process reward model** (PRM) is a language model that assigns to each step of a solution a score that estimates the probability that the steps so far are correct. For a solution $c$ with $T$ steps, let $c_t$ be the prefix of $c$ that ends at step $t$ and $r(c_t)$ the score the model gives to that prefix. To compare solutions, the source that trains PRMs at scale reduces the step scores to a single score for the whole solution, the product of the step scores,

$$r(c) = \prod_{1 \le t \le T} r(c_t),$$

so that a search or a policy can be optimized against the correctness of the steps rather than of the final answer alone. The process reward model contrasts with the [[Outcome reward model|outcome-supervised reward model]], which scores a whole solution by whether its final answer is correct; the process reward model gives the finer, per-step signal that Lightman et al. (2023) credit process supervision with making credit assignment easier ([[lightman2023lets]], Section 6.1).

```quote
We evaluate two main approaches to training reward models (RMs) (Christiano et al., 2017; Ziegler et al., 2019; Menick et al., 2022), also known as verifiers (Cobbe et al., 2021). [...] In both approaches, we implement the RM as a LM, trained to predict a binary label as either a 'correct' or 'incorrect' token after each step. [...] For the process-supervised RM (PRM), the binary label after each step indicates whether the steps so far are correct. Because we lack reliable programmatic means for determining the correctness of intermediate steps, we use human annotations for these labels, as described in Section 2.7. A policy which maximizes the PRM score thus selects each step to maximize the RM-estimated probability of the steps so far being correct.
```

> [!notation]
> - $T$ — the number of steps of a solution: a sequence of reasoning steps that ends with the final answer, written $c$.
> - $c_t$ — the prefix of the solution $c$ that ends at step $t$: the problem and the first $t$ steps.
> - $r(c_t)$ — the score of the process reward model on the prefix $c_t$: its estimate of the probability that the steps so far are correct; $r(c)$ is the score of the whole solution $c$: a single score for the solution, the product of the step scores.

## Remarks

- The entry is defined from Uesato et al. (2022), Section 2.4: a language model trained to predict a binary label after each step indicating whether the steps so far are correct, with the labels from human annotations of the first major mistake in the model's solution (Section 2.7). Lightman et al. (2023) train the same kind of model at larger scale and give the scoring rule of the product ([[lightman2023lets]], Section 2.6); the formula above is theirs, and the labels in the statement are the source's binary ones.
- Lightman et al. (2023) train their PRMs to predict the correctness of each step after the last token of the step, as a single token, maximizing the log-likelihood of these target tokens, so that the model trains in a standard language-model pipeline; one forward pass over the whole solution gives all step-level predictions (Section 2.6). Their labels are three-way, positive, negative or neutral, where neutral marks an ambiguous step; training predicts all three labels, and when scoring a solution a neutral step is treated as positive (Section 2.4, Appendix F).
- The product is one of the two reductions of the step scores to a solution score the source compares, the minimum being the alternative; crossed with the two ways of treating a neutral label this gives the four scoring strategies the source reports, which differ little, and the source says the product carries a slight bias against solutions with a larger number of steps (Lightman et al. 2023, Appendix F.2). Uesato et al. (2022) do not state a reduction of the step scores to a solution score; they use the PRM to select each step to maximize the score of the steps so far, and for reranking of whole solutions (Sections 2.4 and 2.5).
- The process reward model is a reward model in the sense of [[Reinforcement learning from human feedback]] in that it is fitted to human feedback and scores a model output; its feedback differs from that procedure's, which fits a reward model to comparisons between pairs of trajectory segments: here the feedback is a label on each step of one solution. The entry leaves `approach`, `on-policy`, `value-function`, `world-model`, `trust-region` and `baseline` empty: the process reward model is the score against which a policy or a search is optimized, and neither source describes it as one of those algorithmic choices. `action-space` is discrete because a step is drawn from the discrete vocabulary of the language model.
- The sources evaluate the process reward model differently. Lightman et al. (2023) evaluate it by best-of-N selection over uniformly sampled solutions from a fixed generator (Section 2.1). Uesato et al. (2022) evaluate it by RM-weighted reranking of whole solutions at test time (Section 2.5) and, inside PRM-RL, a training procedure in which the PRM selects each generated step by its score over samples from the improving policy (Section 2.6). The process reward model itself is trained by supervised learning on the step labels in both sources, not by reinforcement learning.