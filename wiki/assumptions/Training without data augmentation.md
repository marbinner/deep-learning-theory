---
type: assumption
summary: Every training input is the original example; no randomly transformed copy of an input is used in training or in evaluating the posterior.
axis: data
source: "[[izmailov2021what]]"
locator: "Section 4"
review: draft
---

No data augmentation is applied: each training example $(x_i,y_i)$ enters the likelihood as the original input $x_i$, not as one of its random transforms, and the posterior density is evaluated on the original training sample.

```quote
We do not use any data augmentation, both because the random augmentations introduce stochasticity
into the evaluation of the posterior log-density and its gradient, and because the expected randomly perturbed log-likelihood does not have a clean interpretation as a valid likelihood function
(Wenzel et al., 2020).
```

## Remarks

- The source's reason for omitting augmentation is that augmented inputs make the log-density and its gradient stochastic and do not define a clean likelihood; see [[Principled data-augmentation likelihood]] for one construction that does define a likelihood.
- [[wenzel2020how]] use random crops and flips on CIFAR-10, so their default CIFAR-10 experiment does not satisfy this condition; [[noci2021disentangling]] compare with and without it.
