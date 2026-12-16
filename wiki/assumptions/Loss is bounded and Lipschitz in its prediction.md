---
type: assumption
summary: The loss is bounded in absolute value and Lipschitz in the prediction it takes as its first argument.
axis: objective
source: "[[edelman2022inductive]]"
locator: "Theorem A.4"
review: draft
---

The loss $\ell(\hat y,y)$ on one example is bounded by $D_\ell$ and is $M_\ell$-Lipschitz in its first argument: for all predictions $\hat y,\hat y'$ and labels $y$,

$$\lvert\ell(\hat y,y)\rvert\le D_\ell,\qquad\lvert\ell(\hat y,y)-\ell(\hat y',y)\rvert\le M_\ell\lvert\hat y-\hat y'\rvert.$$

```quote
Let $\mathcal{D}$ be a distribution over $\mathcal{X}\times\mathbb{R}$ and let $\ell:\mathbb{R}\times\mathbb{R}$ be a $b$-bounded loss function that is $L$-Lipschitz in its first argument.
```

> [!notation]
> - $D_\ell$ — the absolute bound on the loss of one example; the source writes `b`.
> - $M_\ell$ — the Lipschitz constant of the loss in its first argument; the source writes `L`.

## Remarks

- The source states the condition in its Theorem A.4, which is Bartlett and Mendelson (2002)'s uniform bound for a class of functions with a bounded Lipschitz loss. It writes the bound on the loss as `b` and the Lipschitz constant as `L`; this note writes $D_\ell$ and $M_\ell$ because $B$ is the batch size and $L$ is the depth in this wiki.
- The condition is on the objective part of the setup; it is distinct from [[Bounded loss on one example]], which bounds the loss but does not ask it to be Lipschitz, and from [[Bounded Lipschitz loss and composition]], which also restricts the target functions and their composites.
