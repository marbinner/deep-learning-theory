---
type: assumption
summary: "A near-homogeneous network: a network whose output and subgradient grow no faster than two polynomials of degree at most M around a degree-M homogeneous leading term, covering residual connections and non-homogeneous activations."
axis: architecture
source: "[[cai2025implicit]]"
locator: "Assumption 1"
review: draft
---

Let $M \ge 1$. The [[Near-homogeneous network]] condition holds when the network $f$ is near-$M$-homogeneous with polynomials $\mathsf{p}$ and $\mathsf{q}$ of degree at most $M$ as in Definition 1 of the source: for every training input, every parameter value and every subgradient $h$ of $f$ at that point, $|\langle h, \theta\rangle - M f(\theta; x)| \le \mathsf{p}'(\lVert \theta \rVert)$, $\lVert h \rVert \le \mathsf{q}'(\lVert \theta \rVert)$ and $|f(\theta; x)| \le \mathsf{q}(\lVert \theta \rVert)$. The degree $M$ is the minimum for which the definition holds. Every $M$-homogeneous network is near-$M$-homogeneous, and a near-$M$-homogeneous network is also near-$(M+1)$-homogeneous, so $M$ is taken to be the smallest such degree. The paper's abstract states that the class covers networks with residual connections and non-homogeneous activation functions; a network whose output has no dominant homogeneous part is outside it.

> [!notation]
> - $M$ — the order of homogeneity of the network, the minimum degree for which near-homogeneity holds.
> - $\mathsf{p}$ — the polynomial that bounds the deviation of $\langle h, \theta\rangle$ from $M f(\theta; x)$, the homogeneous error.
> - $\mathsf{q}$ — the polynomial that bounds the norm of the subgradient and the size of the output.
> - $h$ — a subgradient of the network at the given parameters and input.

```quote
Assumption 1 (Near-homogeneous network). Let $M\geq 1$. We assume that the network $f$ is near-$M$-homogeneous with polynomials $\mathsf{p}(\cdot)$ and $\mathsf{q}(\cdot)$, as described in Definition 1.
```

## Remarks

- The source's examples of near-homogeneous but not homogeneous networks are those using residual connections or non-homogeneous activation functions; its Example 4.4 lists an $L$-layer MLP with $k$-th power of ReLU activation, VGG-$L$, and ResNet-$L$ and DenseNet-$L$ without batch normalization.
- The condition restricts the architecture only; it says nothing about the data, the loss or the optimizer.