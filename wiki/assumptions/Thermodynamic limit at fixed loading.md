---
type: assumption
summary: The number of neurons tends to infinity while the block size of correlated patterns stays fixed and the loading rate, the number of blocks per neuron, is held constant.
axis: regime
models: ["[[Hopfield network]]"]
source: "[[callegaris2026dmft]]"
locator: "Section II, Eqs. (1) and (2)"
review: draft
---

The **thermodynamic limit at fixed loading** takes the number of neurons $N \to \infty$ while the block size $s$ of correlated patterns remains fixed to $O(1)$ and the loading rate $\alpha$, the number of blocks per neuron, is held fixed. The number of stored patterns per neuron is therefore $s\alpha$.

> [!notation]
> - $N$ — the number of neurons of the network.
> - $s$ — the number of patterns in each block of the correlated ensemble.
> - $\alpha$ — the loading rate: the number of blocks of correlated patterns per neuron, held fixed as $N \to \infty$.

```quote
We consider $N$ neurons and $p$ independent blocks. Each block contains
$s$ correlated binary memory patterns. The block size $s$ remains fixed to
$O(1)$ as $N\to\infty$.
[...]
The loading rate $\alpha=p/N$ is held fixed in the thermodynamic limit.
The number of stored patterns per neuron is $s\alpha$.
```

## Remarks

- [[callegaris2026dmft]] uses this regime for its block-correlated model and its DMFT equations, with the columns of the pattern matrix indexed by the $s$ descendants of each block.
- [[toya2000bistability]] also takes the thermodynamic limit $N \to \infty$ with $\alpha = p/N$ fixed and $s$ a fixed parameter (Sections II and IV of that paper).
