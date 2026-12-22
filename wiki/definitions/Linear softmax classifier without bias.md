---
type: definition
kind: object
axis: architecture
summary: "The model of multiclass logistic regression: one weight vector for each class, whose inner products with the input are turned into class probabilities by the softmax."
source: "[[tsiolis2026sgd]]"
locator: "Section 1.3, Eq. (1.2)"
models: ["[[Generalized linear model]]"]
review: draft
---

The model has one weight vector $w_i \in \mathbb{R}^d$ for each of $q$ classes and gives an input $x$ the class probabilities

$$\rho_i(x) = \frac{\exp(\langle w_i, x \rangle)}{\sum_{k=1}^q \exp(\langle w_k, x \rangle)}.$$

It has no bias and no hidden layer. Training it on the [[Cross-entropy loss|cross-entropy loss]] is **multiclass logistic regression**.

```quote
We fit data from the mixture model via $K$-class logistic regression, which takes input $\bm{x}\in\mathbb{R}^{d}$ and predicts an associated mixture component (label) $y\in[K]$. The weights $\bm{W}=[\bm{w}_{1},\dots,\bm{w}_{K}]\in\mathbb{R}^{d\times K}$ of the model induce a probability distribution over $[K]$ and are trained to minimize the cross-entropy loss
```

> [!notation]
> - $q$ — the number of classes.
> - $\rho_i$ — the probability that the model gives to class $i$; the source writes it `p_i`.

## Remarks

- The features are the inputs themselves and do not change during training. The dynamics are nonlinear because of the softmax and the loss.
