---
type: assumption
summary: Every latent class carries the same probability of the input distribution, so a class drawn for an anchor has the same probability as any other.
axis: target
source: "[[chuang2020debiased]]"
locator: "Section 3"
review: draft
---

The inputs carry a finite set of latent classes $\mathcal{C}$, and the class of an input is drawn from a distribution $\rho$ that is uniform on $\mathcal{C}$: every class has the same probability, and the probability that a second input drawn independently is of a different class from the first is one minus it.

```quote
Similar to [1], we assume an underlying set of discrete latent classes $\mathcal{C}$ that represent semantic content, i.e., similar pairs $(x,x^{+})$ have the same latent class. [...] We assume that the class probabilities $\rho(c)=\tau^{+}$ are uniform, and let $\tau^{-}=1-\tau^{+}$ be the probability of observing any different class.
```

> [!notation]
> - $\mathcal{C}$ — the set of latent classes of the inputs, a finite set.
> - $\rho$ — the distribution over the classes $\mathcal{C}$ from which the class of an input is drawn.
> - $\tau_{+}$ — the probability that an input drawn from the data distribution is of the class of a given input; with $\rho$ uniform this is the reciprocal of the number of classes. The source writes it `tau^{+}`.
> - $\tau_{-}$ — the probability that an input drawn from the data distribution is of a different class from a given input; the source writes it `tau^{-}`.

## Remarks

- [[chuang2020debiased]] and [[robinson2021contrastive]] state their results under it: the former in Section 3, where it makes the probability that a negative drawn from the data distribution is a false negative the single number $\tau_{+}$, and the latter in Theorem 5, where $\rho$ uniform is a condition of the bound.
- [[saunshi2019theoretical]] does not assume this of the data: its class distribution $\rho$ is left arbitrary ("we make no assumption about the functional form of the class-conditional distributions or of $\rho$"), and the condition its theorems in the main paper take is on another object — the distribution over the classes of a downstream task, which is assumed uniform, with the general case stated and proved in the appendix (Section 2, footnote 4). The coefficient of the intraclass deviation of its Theorem 4.5 is built from the probability that two classes drawn from $\rho$ are the same, with no uniformity of $\rho$ in the statement; the wiki's reading is that this is what makes it depend on the overlap alone, and the paper does not say so.
- The source of the debiased loss says that its theory assumes the class distribution is close to uniform, that this is often not the case in its own benchmarks, and that its objective nevertheless improved over the baselines there (Section 5.5); that robustness is an observation and not a result.
- [[Balanced class sizes]] is the condition of an experiment that has the same number of training examples in every class; this condition is about the probability of a class under the data distribution, and one does not imply the other.
