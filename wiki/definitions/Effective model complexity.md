---
type: definition
kind: quantity
aliases: [EMC]
summary: The largest number of training samples on which a training procedure still reaches approximately zero training error.
source: "[[nakkiran2021deep]]"
locator: "Definition 1"
about: ["[[Double descent]]"]
review: draft
---

A *training procedure* $\mathcal{T}$ takes a set $S$ of labelled training samples and returns a classifier $\mathcal{T}(S)$. Its **effective model complexity** with respect to a data distribution $\mathcal{D}$ and a tolerance $\tau > 0$ is

$$\mathrm{EMC}_{\mathcal{D}, \tau}(\mathcal{T}) = \max \left\{ n : \mathbb{E}_{S \sim \mathcal{D}^n} \left[ \mathrm{Error}_S(\mathcal{T}(S)) \right] \le \tau \right\},$$

where $\mathrm{Error}_S(M)$ is the mean error of the model $M$ on the training samples $S$.

> [!notation]
> - $\mathcal{T}$ — a training procedure: a map from a set of training samples to a classifier.
> - $\tau$ — the tolerance: the largest training error that still counts as fitting the samples.
> - $\mathrm{EMC}_{\mathcal{D}, \tau}(\mathcal{T})$ — the effective model complexity of $\mathcal{T}$.
> - $\mathrm{Error}_S(M)$ — the mean error of the model $M$ on the samples $S$.
> - $M$ — a trained model.

```quote
Definition 1 (Effective Model Complexity) The Effective Model Complexity (EMC) of a training procedure $\mathcal{T}$, with respect to distribution $\mathcal{D}$ and parameter $\epsilon>0$, is defined as:

$\displaystyle\mathrm{EMC}_{\mathcal{D},{\epsilon}}(\mathcal{T}):=\max\left\{n~|~\mathbb{E}_{S\sim\mathcal{D}^{n}}[\mathrm{Error}_{S}(\mathcal{T}(S))]\leq{\epsilon}\right\}$

where $\mathrm{Error}_{S}(M)$ is the mean error of model $M$ on train samples $S$.
```

## Remarks

- The procedure includes everything that affects the result: the architecture, its size, the optimizer and the length of training. Training for longer or widening the network both raise the effective model complexity.
- The source has no principled way to choose the tolerance and uses $\tau = 0.1$ in its experiments.
- The source writes the tolerance as `\epsilon`. It is $\tau$ here because the pages on double descent use the letter epsilon for the label noise.
