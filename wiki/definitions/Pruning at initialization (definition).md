---
type: definition
kind: procedure
axis: algorithm
summary: A procedure that scores the weights of a network at its initialization, keeps the weights with the highest scores, and trains the resulting subnetwork with the mask fixed.
source: "[[lee2019snip]]"
locator: "Abstract, Section 4.1 and Algorithm 1"
review: draft
---

Let $f(x;\theta)$ be a network with $p$ parameters, initialized at $\theta_0$. A **pruning mask** is a vector $\mu \in \{0,1\}^{\lvert\theta\rvert}$, and the pruned subnetwork has parameters $\mu \odot \theta$, where $\odot$ is the element-wise product. **Pruning at initialization** is the procedure that

1. assigns every weight a score from the network at $\theta_0$,
2. sets the entries of $\mu$ to one for the weights with the highest scores and to zero for the rest, so that a chosen fraction of the weights is kept, and
3. trains the subnetwork $f(x; \mu \odot \theta_0)$ with $\mu$ fixed.

The scores may be computed in one step, from one mini-batch of data, or iteratively, from the masked network of the previous step; the first is called single-shot pruning at initialization. Nothing in the procedure requires that the dense network be trained first, which is what separates it from [[Iterative magnitude pruning|iterative magnitude pruning]].

> [!notation]
> - $\mu$ — the pruning mask, a vector in $\{0,1\}^{\lvert\theta\rvert}$: one for a kept weight and zero for a removed one.

```quote
In this work, we present a new approach that prunes a given network once at initialization prior to training. To achieve this, we introduce a saliency criterion based on connection sensitivity that identifies structurally important connections in the network for the given task. [...] Once the sensitivity is computed, only the top-$\kappa$ connections are retained, where $\kappa$ denotes the desired number of non-zero weights. [...] After pruning, the sparse network is trained in the standard way.
```

## Remarks

- The source calls the procedure single-shot network pruning and gives it as Algorithm 1. It names the mask `c` and the number of kept weights `κ`; here the mask is $\mu$, as in [[Winning ticket]], and the number of kept weights is set by the fraction the procedure keeps.
- The procedure fixes no scoring rule: [[Connection sensitivity]], [[Synaptic saliency|synaptic flow]] and the magnitude of the weights are three scores that have been used with it. Which score is used is the subject of the statements that cite this definition.
- Later work calls the general problem of choosing a mask before training **foresight pruning** ([[wang2020picking]], Section 3).
- Iterative scoring, in which the scores are computed again from the masked network, is the variant that SynFlow uses, with a score that is positive and needs no data ([[tanaka2020pruning]], Section 6).
