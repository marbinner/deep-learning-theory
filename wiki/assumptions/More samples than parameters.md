---
type: assumption
aliases: [Underparameterized regime]
summary: There are more training examples than the model has trainable parameters.
axis: regime
source: "[[bahri2024explaining]]"
locator: "Section 2.2.2"
review: draft
---

The number of training examples exceeds the number of trainable parameters, $n > p$.

```quote
If we construct a sufficiently smooth estimator for $\mathcal{F}$ by interpolating among $P$ randomly chosen points from the (arbitrarily large) training set, then by the argument above the loss will be bounded by $\mathcal{O}(P^{-1/d})$.
```

## Remarks

- The source heads the section "Underparameterized parameter scaling" and takes the training set to be arbitrarily large, so that the number of parameters is what limits the model.
- The opposite condition is [[More parameters than samples]].
