---
type: paper
title: "The AdEMAMix Optimizer: Better, Faster, Older"
authors: ["Matteo Pagliardini", "Pierre Ablin", "David Grangier"]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2409.03137"
summary: Proposes AdEMAMix, a modification of Adam that adds a second, slow exponential moving average of the gradient, reporting faster convergence in language-model and vision training and slower forgetting in language-model training.
review: draft
---

## What it shows

- **AdEMAMix** (Section 3, the equation labelled AdEMAMix, and Algorithm 1): [[Adam]] with a second exponential moving average of the gradient, whose decay rate is close to one, added to the bias-corrected fast average with a coefficient. The slow average is not bias-corrected, and the coefficient and the decay rate of the slow average are raised from small values by schedulers over training (Section 3, Appendix A.1).
- **Faster convergence at the same number of iterations** (Section 4): the paper reports that AdEMAMix outperforms its AdamW baseline at every model size and number of iterations it tried, for transformers of 110M, 335M and 1.3B parameters trained on RedPajama and for Mamba models of 168M parameters trained on FineWeb. A 1.3B-parameter model trained on 101B tokens is reported to perform comparably to an AdamW model trained on 197B tokens.
- **Slower forgetting** (Figure 4): a batch injected into the training data at a given step is forgotten more slowly under AdEMAMix than under AdamW, measured by the loss on that batch after it is no longer seen.
- **Increasing the momentum of AdamW is not enough** (Section 4.1): the paper reports that raising the decay rate of Adam's gradient average, with or without a scheduler on it, does not improve on the baseline, which is its argument for a second average rather than a larger one.

## Limits

- The evidence is empirical. The paper gives a two-dimensional toy illustration on the Rosenbrock function and experiments on transformers, Mamba models and vision transformers; it proves no convergence result for AdEMAMix.
- The gain is not uniform over settings: on an 86M-parameter vision transformer trained for 320 epochs on ImageNet-1k, a setting with little data per parameter, the paper reports that it does not observe an improvement from AdEMAMix over the tuned baseline (Section 4.3, Figure 6(c)).
- The paper states that the method suits settings in which the number of iterations is large, and that keeping gradient information over thousands of steps can be a problem where the distribution shifts suddenly (Section 3, Limitations).
