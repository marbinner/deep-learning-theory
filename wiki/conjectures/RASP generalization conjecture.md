---
type: conjecture
summary: A decoder-only transformer trained to completion on an algorithmic task is likely to length-generalize when the task has a short RASP-L program and the training data rules out shorter programs that fit it in distribution only.
status: open
provenance: published
source: "[[zhou2023what]]"
locator: "Section 2"
assumes: ["[[Training on shorter sequences than the test sequences]]", "[[Algorithmic reasoning tasks]]", "[[Trained by next-token prediction on task instances]]", "[[Trained to completion on the training distribution]]"]
uses: ["[[RASP-L program]]"]
architectures: ["[[Transformers]]"]
shows: ["[[Length generalization (definition)]]"]
review: draft
---

A decoder-only transformer trained to completion on an [[algorithmic reasoning tasks|algorithmic reasoning task]] is likely to [[length generalization (definition)|length-generalize]] when three conditions hold. **Realizability**: the true next-token function of the task can be computed by one causal transformer at every input length. **Simplicity**: that representation can be written as a short [[RASP-L program]]. **Diversity**: the training data is diverse enough that no shorter RASP-L program agrees with the task on the training distribution and disagrees outside it. The paper states the conjecture and reports experiments consistent with it, and it calls the conjecture phenomenological rather than mechanistic: it predicts which tasks generalize, and does not claim that training finds the compiled program.

```quote
A decoder-only autoregressive Transformer is likely to length-generalize when trained to completion on an algorithmic task if the following conditions hold. [...] Realizability. The true next-token function for the task can be represented by a single causal Transformer which works on all input lengths. [...] Simplicity. This representation is “simple”, meaning it can be written in RASP-L (a learnable subset of RASP defined in Section 3). [...] Diversity. The training data is sufficiently diverse, such that there does not exist any shorter RASP-L program which agrees with the task in-distribution but not out-of-distribution.
```

## Remarks

- The conjecture is about which tasks are amenable to length generalization, not about which architectures or encodings achieve it; the paper says it employs standard decoder-only transformers with learned positional embeddings throughout and does not vary the architecture (Section 2.1).
- The three conditions are not independent in the paper's reading: simplicity implies realizability, since a short RASP-L program is a representation by one transformer at every length, and diversity is about the training distribution rather than the task alone.
- The paper reports that the conjecture agrees with its experiments on seven tasks, that changing the input format of addition and parity so that they have short RASP-L programs makes them generalize, and that a minimum-degree model of learning from Abbe et al. (2023) predicts the wrong behaviour in one setting where the conjecture predicts the right one (Sections 4 to 6).
- The initialization is not reported or varied by the source, so it is left out of the claim and of `independent-of`.
- [[huang2025formal]] prove a formal version for an idealized learner, which fits causal transformers exactly on all inputs up to half their context and nearly minimizes a norm-based regularizer. This learner length-generalizes on a target exactly when a Limit Transformer that is Periodic and Local expresses it: [[Under minimum-regularizer fitting a transformer length-generalizes exactly on what a periodic and local Limit Transformer expresses]]. The learner is not gradient descent, so the conjecture about trained transformers stays open.
