---
type: assumption
summary: The network output is positively homogeneous of order L in its parameters, the training follows gradient flow on the importance tempering loss, and at some time the loss falls below one over the sample size.
axis: [architecture, algorithm]
source: "[[lu2022importance]]"
locator: "Assumption 1 and Theorem 1"
uses: ["[[Homogeneous network]]", "[[Exponential loss]]", "[[Gradient flow (definition)]]"]
review: draft
---

The model is a [[homogeneous network]]: its output satisfies $q(x, \alpha\theta) = \alpha^{L} q(x, \theta)$ for every $\alpha > 0$ and some constant $L > 0$, as fully connected or convolutional networks with ReLU or LeakyReLU activations do ([[lu2022importance]], Assumption 1, which lists them as widely used examples; a network of that kind is homogeneous when its bias terms are removed, as [[Homogeneous network]] says). Training follows [[gradient flow (definition)]] on the [[Importance tempering|importance tempering]] loss, and at some time $t_0$ the loss is below the separation threshold $1/n$ of the sample — the wiki's condition of training loss below the separation threshold, with the threshold $1/n$ that the exponential loss averaged over $n$ examples carries. Under these conditions the margin theorem applies: every limit point of the normalized parameters is a KKT point of the minimum-norm separation problem with per-group margins.

```quote
There exists a constant $L>0$ such that $$q(x,\alpha\theta)=\alpha^{L}q(x,\theta),\forall\alpha>0.$$ This assumption includes $L$-layer fully-connected and convolutional neural networks with ReLU or LeakyReLU activations as widely used examples. [...] If there exists a time $t_{0}$ such that $\mathcal{L}^{\text{IT}}(\theta(t_{0}))<\frac{1}{n}$, then any limit point of $\frac{\theta(t_{0})}{\|\theta(t_{0})\|}$ is along the direction of (i.e., a scalar multiple of) a Karush-Kuhn-Tucker (KKT) point of the following minimum-norm separation problem:
```

> [!notation]
> - $t_0$ — the time from which the training loss is below the threshold, as in the wiki's registry.
> - $q$ — the network output, as in [[Importance tempering]].
> - $\alpha$ — the positive scaling factor of the homogeneity condition, the source's; not a quantity of the wiki's registry.

## Remarks

- The condition combines three the wiki already has: a [[homogeneous network]], the [[exponential loss]] and the condition of training loss below the separation threshold; the threshold here is $1/n$ rather than $1$, because the source's loss is averaged over the $n$ examples.
- It restricts the architecture (homogeneity), the algorithm (gradient flow, not SGD) and the regime (the loss below the threshold); the source's theorems on the bound and on minority collapse add the two-layer 2-homogeneous network and the extreme imbalance, which the statements themselves name.
- The source's experiments train with SGD to convergence, where none of this is verified; the theorems are about the implicit bias of the idealized dynamics.