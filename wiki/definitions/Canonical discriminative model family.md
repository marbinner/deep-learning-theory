---
type: definition
kind: object
summary: A family of discriminative models whose distribution over a candidate target is a softmax of the inner product of a representation of the input and a context map of the target.
axis: target
source: "[[roeder2021linear]]"
locator: "Section 2.2, Eq. (1)"
review: draft
---

The **canonical discriminative model family** consists of the models that assign to a candidate target $y$ given an input $x$ and a set $\mathcal{T}$ of candidates the probability

$$q_\theta(y \mid x, \mathcal{T}) = \frac{\exp\bigl(h(x)^\top c(y)\bigr)}{\sum_{y' \in \mathcal{T}} \exp\bigl(h(x)^\top c(y')\bigr)},$$

where $h$ is the representation of the input and $c$ the context map of the target, both with values in $\mathbb{R}^M$. The two maps may share parameters and may be any functions; the family is defined by the form of the distribution and not by the class of functions.

```quote
The model family is defined by its parametric probability of target context variable ${\mathbf{y}}$ given observed data ${\mathbf{x}}$ and a set $\mathbf{S}$ comprising the true label ${\mathbf{y}}$ and a collection of distractors ${\mathbf{y}}^{\prime}$: $\displaystyle p_{\bm{\theta}}({\mathbf{y}}|{\mathbf{x}},\mathbf{S})$ $\displaystyle=\frac{\exp({\mathbf{f}}_{\bm{\theta}}({\mathbf{x}})^{\top}{\mathbf{g}}_{\bm{\theta}}({\mathbf{y}}))}{\sum_{{\mathbf{y}}^{\prime}\in\mathbf{S}}\exp({\mathbf{f}}_{\bm{\theta}}({\mathbf{x}})^{\top}{\mathbf{g}}_{\bm{\theta}}({\mathbf{y}}^{\prime}))},$ (1)
```

> [!notation]
> - $h$ — the representation: the vector that a model computes for an input. The source writes `f`.
> - $c$ — the context map: the vector that a model computes for a target. The source writes `g`.
> - $\mathcal{T}$ — the set of candidate targets among which a model chooses for a given input. The source writes `S`.
> - $M$ — the dimension of the representation and of the context map.
> - $q_\theta$ — the conditional distribution that a model with parameters $\theta$ assigns to a target, given an input and the set of candidate targets.

## Remarks

The family contains supervised classification, in which $\mathcal{T}$ is the fixed set of class labels and $c(y)$ is the column of the weight matrix of the final projection layer for class $y$; contrastive predictive coding; [[Masked language modelling|masked language modelling]]; and the multi-class N-pair loss of deep metric learning, which the source reduces to the form in its Appendix D.5.

The set of candidates is treated as random, which is what lets the same form cover supervised, self-supervised and metric learning: in a supervised problem it is deterministic, and in a self-supervised one it is drawn with the input.
