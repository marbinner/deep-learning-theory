---
type: definition
kind: procedure
summary: Adapting a pretrained network to a target task by updating only a chosen subset of its layers and keeping the other layers at their pretrained values.
axis: algorithm
source: "[[lee2022surgical]]"
locator: "Section 2, Eq. (1)"
review: draft
---

**Surgical fine-tuning** chooses a subset $J \subseteq \{1, \ldots, L\}$ of the $L$ layers of a pretrained network, where layer $l$ has parameters $\theta_l$, and minimizes the empirical target loss only over the parameters of the layers in $J$, keeping $\theta_l$ at its pretrained value for every $l \notin J$.

> [!notation]
> - $J$ — the set of indices of the layers that are tuned.
> - $\hat{\mathcal{L}}_{\mathrm{tgt}}$ — the empirical loss on the labeled target data.

```quote
Our main focus is analyzing surgical fine-tuning, in which we fine-tune only a subset of layers of the pre-trained model while keeping the others frozen. Denote the pre-trained model as $f=f_{n}\circ\ldots\circ f_{1}(x)$, where each layer $f_{i}$ has parameters $\theta_{i}$, and the empirical target loss as $\widehat{\mathcal{L}}_{\mathrm{tgt}}$. Formally, surgical fine-tuning with respect to a subset $S\subseteq\{1,\ldots,n\}$ of layers is defined as solving the optimization problem
```

## Remarks

- The source writes the depth as `n` and the subset of tuned layers as `S`; this note writes the depth as $L$ and the subset as $J$, because the wiki reserves $n$, $S$, $i$ and $j$ for samples, the training sample and their indices.
- Typical choices are all layers, $J = \{1, \ldots, L\}$; the last layer, $J = \{L\}$; the last few layers; or an early block starting at the first layer. The source's novelty is considering the earlier choices and freezing later layers.
- The procedure does not fix how large the subset may be beyond the layer blocks it considers, nor which subset should be chosen for a given shift; those are the questions studied by [[lee2022surgical]].
