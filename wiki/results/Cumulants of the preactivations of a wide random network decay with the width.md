---
type: result
summary: In a wide random multilayer perceptron with Gaussian weights, the r-th cumulant of a layer's preactivation has expected squared size of order the width to the power 2 - r, or 1 - r, as the width grows.
rigor: proved
kind: corollary
provenance: published
source: "[[wu2026estimating]]"
locator: "Corollary S.2.14"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Gaussian initialization of a fully connected network]]", "[[Width and input dimension grow together]]"]
independent-of: [target, objective, algorithm]
about: ["[[Neural network Gaussian process]]"]
review: draft
---

Let a [[multilayer perceptron]] of depth $L$ have no biases, polynomial activation functions, and the [[Gaussian initialization of a fully connected network]] with $\sigma_w^2 = 2$ and $\sigma_b^2 = 0$, with every width equal to the input dimension ([[width and input dimension grow together]]). Write $z^{(\ell)}(x)$ for the pre-activation of layer $\ell$ on an input $x$, and let $x \sim \mathcal{N}(0, I_m)$ be a random input ([[isotropic Gaussian covariates]]). Then for every order $r \ge 1$, every layer $\ell \in [L]$ and every choice of indices $i_1, \dots, i_r \in [m]$,

$$\mathbb{E}\left[\left|\operatorname{cum}_r\bigl(z^{(\ell)}(x)\bigr)_{i_1,\dots,i_r}\right|^2\right] = \begin{cases} O(m^{2-r}) & \text{if } r \text{ is even and every index occurs an even number of times}, \\ O(m^{1-r}) & \text{otherwise}, \end{cases}$$

as $m \to \infty$ with $L$, $r$ and the activation functions held fixed. The expectation is over the random weights, at the fixed input distribution.

```quote
Corollary S.2.14. Let $r\geq 1,\ell\in[L+1],n\geq 1$ and fix $i_{1},...,i_{r}\in[n]$. Then

$$\mathbb{E}\left[\left|\kappa_{r}[Z^{(\ell)}]_{i_{1},...,i_{r}}\right|^{2}\right]=\begin{cases}O(n^{2-r})&\parbox[t]{227.62204pt}{\centering if \(r\) is even, and each value in \(i_{1},\ldots,i_{r}\)\\
appears with even multiplicity, \@add@centering}\\
O(n^{1-r})&\parbox[t]{227.62204pt}{\centering otherwise.\@add@centering}\end{cases}$$

[...]

Proof. Consider $\mathbb{E}\left[\kappa_{r}[Z^{(\ell)}]_{i_{1},...,i_{r}}^{p}\right]$ for $p\geq 2$ even. Applying Proposition S.2.9, we get a prefactor of $n^{-\frac{1}{2}pr}$, multiplied by fully-contracted diagram produced by pairing $p$-copies of $\kappa_{r}[X^{(\ell)}]$. If $r$ is odd, the maximal number of connected components is $\frac{1}{2}p$, giving $n^{\frac{1}{2}p(1-r)}$. If $r$ is even, the maximal number of connected components is $p$, giving $n^{p(1-\frac{1}{2}r)}$.
```

> [!notation]
> - $\operatorname{cum}_r$ — the $r$-th cumulant tensor of a random vector: its entry at the indices $i_1,\dots,i_r$.
> - $r$ — the order of a cumulant.

## Proof

In the source, Corollary S.2.14 of Appendix S.2.5, from Proposition S.2.12, which says that every fully contracted connected tensor diagram of a layer's cumulants grows like the width, by induction over the layers. Pairing $p$ copies of a cumulant of order $r$ leaves at most $p$ connected components when $r$ is even and every index occurs an even number of times, and at most $p/2$ otherwise, and each component contributes a factor of the width.

## Remarks

- The source writes `n` for the width and `L` for the number of hidden layers, so its layers run from $1$ to `L+1` and its bound is stated for each of them. This wiki writes $m$ for the width, $n$ for the number of training examples and $L$ for the depth, which counts the output layer; there are no training examples here, and the same range of layers is $[L]$.
- The source calls the average over the input at fixed weights a quenched average, and distinguishes it from the annealed average over the weights, which is what the infinite-width literature studies (Section R.3). The bound here is an expectation over the weights, so it says that a typical random network has this behaviour over its inputs; it is not a statement about the distribution of the output over the weights.
- The source uses the bound to decide which cumulants an estimator has to track: those of order at most the maximum order, and, when that order is odd, also the full trace of the cumulant tensor of the next order (Section S.1.1).
