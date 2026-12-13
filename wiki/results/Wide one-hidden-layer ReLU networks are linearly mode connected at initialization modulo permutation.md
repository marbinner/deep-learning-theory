---
type: result
summary: At random initialization, two independent wide one-hidden-layer ReLU networks can be permuted so that the function along their linear interpolation is close to the interpolation of the two functions.
rigor: proved
kind: theorem
provenance: published
source: "[[entezari2022role]]"
locator: "Theorem 3.1"
assumes: ["[[Two-layer ReLU network with an unnormalized readout]]", "[[Uniform initialization scaled by the input dimension and the width]]"]
independent-of: [data, target, objective, algorithm, regime]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
supports: ["[[Most SGD solutions are linearly mode connected modulo permutation]]"]
review: draft
---

Let $f(x;\theta) = \sum_{j=1}^{m} V_j\,\varphi(w_j^\top x)$ be a [[Two-layer ReLU network with an unnormalized readout|two-layer ReLU network]] of width $m$, with first-layer rows $w_j \in \mathbb{R}^d$ and second-layer weights $V_j \in \mathbb{R}$, whose entries are drawn as in [[Uniform initialization scaled by the input dimension and the width]]. Let $\tilde{w}_j$ and $\tilde{V}_j$ be an independent draw of the same kind. Then for every $x \in \mathbb{R}^d$ with $\lVert x \rVert = \sqrt{d}$, with probability at least $1 - \delta$ over the two draws, there is a permutation matrix $P \in \Pi_m$ such that for every $\tau \in [0,1]$,

$$\left| \sum_{j=1}^{m} V_{\tau,j}\,\varphi\bigl(w_{\tau,j}^\top x\bigr) - \tau \sum_{j=1}^{m} V_j\,\varphi(w_j^\top x) - (1-\tau)\sum_{j=1}^{m} \tilde{V}_j\,\varphi(\tilde{w}_j^\top x) \right| = \tilde{O}\bigl(m^{-\frac{1}{2d+4}}\bigr),$$

where $w_{\tau,j} = \tau w_j + (1-\tau)\tilde{w}_{P(j)}$ and $V_{\tau,j} = \tau V_j + (1-\tau)\tilde{V}_{P(j)}$. The permutation depends on the two draws and on $x$, and the bound is uniform in $\tau$ and in the direction of $x$.

```quote
Theorem 3.1 . Let $f_{\mathbf{v},\mathbf{U}}(\mathbf{x})=\mathbf{v}^{\top}\sigma(\mathbf{U}\mathbf{x})$ be a fully-connected network with $h$ hidden units where $\sigma(\cdot)$ is ReLU activation, $\mathbf{v}\in\mathbb{R}^{h}$ and $\mathbf{U}\in\mathbb{R}^{h\times d}$ are the parameters and $\mathbf{x}\in\mathbb{R}^{d}$ is the input. If each element of $\mathbf{U}$ and $\mathbf{U}^{\prime}$ is sampled uniformly from $[-1/\sqrt{d},1/\sqrt{d}]$ and each element of $\mathbf{v}$ and $\mathbf{v}^{\prime}$ is sampled uniformly from $[-1/\sqrt{h},1/\sqrt{h}]$, then for any $\mathbf{x}\in\mathbb{R}^{d}$ such that $\left\|\mathbf{x}\right\|_{2}=\sqrt{d}$, with probability $1-\delta$ over $\mathbf{U},\mathbf{U}^{\prime},\mathbf{v},\mathbf{v}^{\prime}$, there exist a permutation such that $$\left|f_{\alpha\mathbf{v}+(1-\alpha)\mathbf{v}^{\prime\prime},\alpha\mathbf{U}+(1-\alpha)\mathbf{U}^{\prime\prime}}(\mathbf{x})-\alpha f_{\mathbf{v},\mathbf{U}}(\mathbf{x})-(1-\alpha)f_{\mathbf{v}^{\prime},\mathbf{U}^{\prime}}(\mathbf{x})\right|=\tilde{O}(h^{-\frac{1}{2d+4}})$$ where $\mathbf{v}^{\prime\prime}$ and $\mathbf{U}^{\prime\prime}$ are permuted versions of $\mathbf{v}^{\prime}$ and $\mathbf{U}^{\prime}$.
```

> [!notation]
> - $V_j$ — the second-layer weight of unit $j$.
> - $\tilde{V}_j$ — the second-layer weight of unit $j$ in the second draw.
> - $P$ — the permutation matrix of the units of hidden layer $l$.
> - $\Pi_m$ — the set of $m \times m$ permutation matrices.
> - $\tau$ — the position along the linear interpolation, from $0$ at the first network to $1$ at the second.
> - $\delta$ — the failure probability of the theorem.
> - $\zeta$ — the spacing of the grid by which the rows of the two weight matrices are binned in the proof.
> - $\varepsilon$ — the accuracy parameter that the choice of $\zeta$ is set by in the proof.

## Proof

The source proves the theorem in Appendix D. The rows $w_j$ and $\tilde{w}_j$ are binned by a grid of spacing $\zeta$ over $[-1/\sqrt{d}, 1/\sqrt{d}]^d$; within each bin the rows of the two draws are matched, and the rows left over when the bin sizes differ are matched arbitrarily. Hoeffding's inequality bounds the number of leftover rows and the deviation of the pre-activations of the interpolated network from those of each endpoint, and the choice $\zeta = \varepsilon/\sqrt{4d \log(12/\delta)\log(12m/\delta)}$ gives the rate $\tilde{O}(m^{-1/(2d+4)})$.

## Remarks

- The source writes the width as `h`, the first-layer matrix as `U` and the readout as `v`; this note writes $m$, $w_j$ and $V_j$.
- The theorem is about random initialization and says nothing about trained networks. [[entezari2022role]] states it as preliminary support for [[Most SGD solutions are linearly mode connected modulo permutation]] and leaves the extension to the NTK regime for future work.
- The conclusion is about the functions along the interpolation, not about a loss. For a loss that is Lipschitz in the output, the deviation of the functions bounds the loss barrier by the same order, but the source does not state that corollary and this note does not add it.
- The exponent $1/(2d+4)$ depends on the input dimension, so the bound is informative only for a width that grows with $d$. The theorem holds at every width; what fails at a small width is the usefulness of the bound.
- The theorem shows the permutation exists for a given input $x$; it does not construct one efficiently, and the source's empirical search over permutations is a separate matter (Section 4.2).
