---
type: definition
kind: procedure
axis: algorithm
summary: "Iterative magnitude pruning that trains a network, removes the smallest remaining weights, and rewinds the survivors to an early training step rather than to initialization."
source: "[[frankle2020linear]]"
locator: "Section 4.2 and Algorithm 2"
review: draft
---

**Iterative magnitude pruning with rewinding** is the variant of [[Iterative magnitude pruning|iterative magnitude pruning]] that rewinds the surviving weights to their values at an early training step $k$ instead of to their values at initialization. Train the dense network from $\theta_0$ to parameters $\theta_k$ at step $k$; set the pruning mask $\mu$ to all ones; then, in each round, train the masked network from $\mu \odot \theta_k$ to completion, remove the smallest-magnitude surviving weights from $\mu$, and rewind the survivors to $\mu \odot \theta_k$ again. The procedure may prune iteratively in rounds or in one shot to a target sparsity. The resulting subnetwork is trained in isolation from the rewound state and a fixed mask. When $k = 0$ it reduces to [[Iterative magnitude pruning|iterative magnitude pruning with resetting]].

```quote
Iterative magnitude pruning (IMP) is a procedure to retroactively find a subnetwork of the state of the full network at step $k$ of training. To do so, IMP trains a network to completion, prunes weights with the lowest magnitudes globally, and rewinds the remaining weights back to their values at iteration $k$ (Algorithm 2). The result is a subnetwork $(W_{k},m)$ where $W_{k}\in\mathbb{R}^{d}$ is the state of the full network at step $k$ and $m\in\{0,1\}^{d}$ is a mask such that $m\odot W_{k}$ (where $\odot$ is the element-wise product) is a pruned network. We can run IMP iteratively (pruning 20% of weights (Frankle & Carbin, 2019), rewinding, and repeating until a target sparsity) or in one shot (pruning to a target sparsity at once).
```

> [!notation]
> - $\mu$ — the pruning mask, a vector in $\{0,1\}^{p}$: one for a kept weight and zero for a removed one.

## Remarks

- The source writes the mask as `m` and the parameters at step `k` as `W_k`; here the mask is $\mu$, as in [[Winning ticket]], and the parameters are $\theta_k$, the wiki's symbol for parameters at a time.
- The source's procedure prunes globally and one-shot prunes its ImageNet networks for efficiency; it iteratively prunes the other networks (Section 4.2 and Table 1). Its objective during each round is not named in the section, so the procedure fixes the pruning and rewinding rule, not the optimizer or loss.
