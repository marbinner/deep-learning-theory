---
type: definition
kind: object
summary: A network algorithmically aligns with a target function with value M when its modules can be replaced by functions that generate the target and each module is learnable with sample complexity at most M/r.
source: "[[xu2019whatchan]]"
locator: "Definition 3.4"
review: draft
---

A network **algorithmically aligns** with a target function when its computation decomposes into the steps of the algorithm that computes the target, and every such step is itself easy to learn. Formally, let $g$ be a reasoning function and let $G$ be a neural network with $r$ modules $G_i$. Functions $\psi_1, \ldots, \psi_r$ **generate** $g$ for $G$ if replacing each module $G_i$ with $\psi_i$ makes the network compute $g$. The network $(M, \varepsilon, \delta)$-algorithmically **aligns** with $g$ when (1) $\psi_1, \ldots, \psi_r$ generate $g$ and (2) there are learning algorithms $\mathcal{A}_i$ for the modules $G_i$ with $r \cdot \max_i \mathcal{C}_{\mathcal{A}_i}(\psi_i, \varepsilon, \delta) \le M$, where $\mathcal{C}_{\mathcal{A}_i}$ is the sample complexity of learning $\psi_i$ with $\mathcal{A}_i$.

```quote
(Algorithmic alignment). Let $g$ be a reasoning function and $\mathcal{N}$ a neural network with $n$ modules $\mathcal{N}_{i}$. The module functions $f_{1},...,f_{n}$ generate $g$ for $\mathcal{N}$ if, by replacing $\mathcal{N}_{i}$ with $f_{i}$, the network $\mathcal{N}$ simulates $g$. Then $\mathcal{N}$ $(M,\epsilon,\delta)$-algorithmically aligns with $g$ if (1) $f_{1},...,f_{n}$ generate $g$ and (2) there are learning algorithms $\mathcal{A}_{i}$ for the $\mathcal{N}_{i}$'s such that $n\cdot\max_{i}C_{\mathcal{A}_{i}}(f_{i},\epsilon,\delta)\leq M$.
```

> [!notation]
> - $g$ — the target: the reasoning function the network is to compute.
> - $r$ — the number of modules of the network; the source writes it `n`.
> - $G$ — the network, with its modules $G_i$; the source writes it `\mathcal{N}`.
> - $\psi_j$ — the function that replaces module $j$ in an alignment: one step of the algorithm the network simulates; the source writes it `f_j`.
> - $M$ — the alignment value: the budget that $r$ times the largest module sample complexity must not exceed.
> - $\varepsilon$ — the error parameter of the alignment, in the sense of the PAC framework of Definition 3.3 of the source.
> - $\delta$ — the failure probability of the alignment, in the sense of that definition.
> - $\mathcal{A}_i$ — the learning algorithm of module $i$: the algorithm that learns the function that replaces the module.
> - $\mathcal{C}_{\mathcal{A}_i}(\psi_i, \varepsilon, \delta)$ — the sample complexity of the function $\psi_i$ for the learning algorithm $\mathcal{A}_i$: the smallest number of training examples with which $\psi_i$ is $(M', \varepsilon, \delta)$-learnable, in the sense of Definition 3.3 of the source.

## Remarks

- The definition measures a network against an algorithm, not against a dataset: the alignment value $M$ is a property of the pair (network, algorithm) and of the module learning algorithms $\mathcal{A}_i$, and the target enters only through the functions $\psi_j$ that generate it.
- The alignment value resembles the Kolmogorov complexity of the target with respect to the network's modules, and the source says that any alignment with a decent sample complexity is good enough, unless the tightest bound is wanted (Section 3.1).
- Good alignment means small $M$: every step of the simulated algorithm has sample complexity at most $M/r$, so no step should simulate a complex programming construct such as a for-loop, whose sample complexity the source reads as large, since the number of polynomial terms or the norms of their directions can grow with the number of objects a step aggregates over ([[Better alignment of an MLP module with a polynomial target grows with its degree|Theorem 3.5 of the source]]).
- The modules are the parts of the network that the decomposition picks out: for a [[Sum-decomposition architecture]] they are the two multilayer perceptrons and the sum, and for a [[Message-passing GNN|message-passing GNN]] they are the per-layer perceptrons applied to pairs and the aggregations ([[xu2019whatchan]], Section 3).
- The source states the definition for a network with `n` modules and reads it as "a network aligns with an algorithm if it can simulate the algorithm via a limited number of modules, and each module is simple, i.e., has low sample complexity" (Section 3.1).