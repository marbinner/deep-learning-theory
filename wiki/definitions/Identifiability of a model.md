---
type: definition
kind: property
summary: A model is identifiable when two parameter values that assign the same distribution to the observations are the same parameter value.
source: "[[hyvarinen2023identifiability]]"
locator: "Section 2, Eq. (4)"
review: draft
---

A model is a family $\{P_\theta\}$ of distributions on the space $\mathcal{X}$ of observations, indexed by a parameter $\theta$. The model is **identifiable** if the map $\theta \mapsto P_\theta$ is one-to-one: if $P_\theta$ and $P_{\theta'}$ assign the same probability to every $x \in \mathcal{X}$, then $\theta = \theta'$.

```quote
A model $\mathcal{P}$ is said to be identifiable if the mapping ${\bm{\theta}}\in\Theta\mapsto P_{\bm{\theta}}(\mathbf{x})$ is injective (i.e. one-to-one): In other words, if two parameters ${\bm{\theta}}_{1}$ and ${\bm{\theta}}_{2}$ generate the same distribution over the set of observations $\mathcal{X}$, then they are necessarily equal. It is important to note that identifiability is a property of the probabilistic model and not of any particular estimation method.
```

> [!notation]
> - $P_\theta$ — the distribution of the observations under the parameter $\theta$.

## Remarks

Identifiability is a property of the model, not of an estimator: it says that enough data would single out the parameter, and not that a particular algorithm finds it. The definition asks for the same distribution on every observation, so a model can be identifiable and still be estimated only up to the accuracy of a finite sample.

A deep network is not identifiable in this sense. Two parameter vectors that differ by a permutation of the units of a hidden layer compute the same function, so the map from parameters to the distribution of the outputs is many-to-one. The results on [[Identifiability of learned representations]] therefore ask for less: the parameter, or the representation that the model computes, is determined up to an equivalence relation that the model fixes, as in [[Identifiability up to an equivalence relation]].
