---
type: result
summary: Two full-batch gradient steps on a reused batch whose size is proportional to the input dimension learn every direction outside P*, while directions in A* remain unlearned in any finite number of steps.
rigor: proved
kind: theorem
provenance: published
source: "[[dandi2024benefits]]"
locator: "Theorem 3.2"
assumes: ["[[Multi-index model (definition)]]", "[[Isotropic Gaussian covariates]]", "[[Noiseless labels]]", "[[Squared loss]]", "[[Proportional growth of the sample and the input dimension]]", "[[Two-layer network (definition)]]", "[[Symmetric Gaussian initialization with a fixed readout]]", "[[Full-batch gradient descent on a reused batch]]", "[[Analytic activation with non-vanishing derivatives at zero]]", "[[Link with polynomially bounded derivatives]]"]
uses: ["[[Hard directions of a multi-index target]]"]
models: ["[[Multi-index models]]", "[[Two-layer network]]"]
about: ["[[Data reuse in multi-index learning]]"]
review: draft
---

Let the inputs be standard Gaussian in $\mathbb{R}^d$ and let the target be a multi-index model $f^\star(x) = g(Ux)$ with orthonormal index directions and a link whose derivatives are bounded by polynomials. Train a two-layer network with a fixed symmetric Gaussian readout by full-batch gradient descent on the squared loss with ridge penalty $\lambda$, reusing one batch of $n$ examples at every step, in the regime where $n/d$ stays at a positive constant as $n$ and $d$ grow. Suppose the activation is analytic, has polynomially bounded derivatives, has non-zero Gaussian mean slope, and has non-zero derivatives of every order at zero.

Then for sufficiently small positive learning rate $\eta$ and ridge penalty $\lambda$, almost surely over the fixed readout, after two gradient steps the first layer has correlation of order one with every direction in the orthogonal complement of $P^\star$, and for large enough width the first layer asymptotically spans that complement. If instead the whole index subspace equals $A^\star$, then after every finite number of gradient steps the correlation of the first layer with every target direction is $o_d(1)$, with high probability as $n$ and $d$ grow.

```quote
Suppose that $n/d=\alpha>0$. Let $\mathbf{v}^{\star}\in P^{\star}_{\perp}$ denote an arbitrary direction in the orthogonal complement of the subspace $P^{\star}$ defined in definition 3.1 with norm $\sqrt{d}$ and a fixed representation in the basis $W^{\star}$.
Suppose further that the activation function $\sigma$ is analytic, with polynomially bounded derivatives satisfying $\mathbb{E}_{z\sim\mathcal{N}(0,1)}\left[\sigma^{\prime}(z)\right]\neq 0$ and $\sigma^{k}(0)\neq 0\ \forall k\in\mathbb{N}$. Then, for any $g^{\star}$ with derivatives bounded by polynomials, there exist $\eta>0,\lambda>0$ such that almost surely over the choice of $\mathbf{a}$, we have:

$$\left\lVert\frac{\mathbf{W}^{(2)}\mathbf{v}^{\star}}{d}\right\rVert=\Theta_{d}(1)\,,$$

(7)

with high probability as $n,d\rightarrow\infty$. Furthermore, for large enough $p$, $\mathbf{W}^{(2)}$ asymptotically spans $P^{\star}_{\perp}$:

$$\inf_{\mathbf{v}^{\star}\in P^{\star}_{\perp}}\left\lVert\frac{\mathbf{W}^{(2)}\mathbf{v}^{\star}}{d}\right\rVert=\Theta_{d}(1)\,,$$

(8)

with high probability as $n,d\rightarrow\infty$.
In other words, directions $\mathbf{v}^{\star}\in P^{\star}_{\perp}$ are learned in $T=2$ gradient steps.

Suppose, however that the teacher subspace $U^{\star}\!=\!A^{\star}$, then:

$$\sup_{\mathbf{v}^{\star}\in U^{\star}}\left\lVert\frac{\mathbf{W}^{(t)}\mathbf{v}^{\star}}{d}\right\rVert=o_{d}(1)\,,$$

(9)

with high probability as $n,d\!\rightarrow\!\infty$, for any finite time $t$. Thus, none of the directions are learned in any finite number of GD steps.
```

> [!notation]
> - $g$ — the link function of the multi-index target.

## Proof

The source proves the theorem as Theorem 3.2 by rigorous dynamical mean-field theory for gradient descent on a fixed batch (Appendix A), using the correlation between the first-layer weights and the label across gradient steps; the hidden progress of the second step is controlled by the derivatives of the activation and the polynomial-bounded derivatives of the link.

## Remarks

- The two statements separate what data reuse can learn from what no finite number of gradient steps on a fixed batch learns: the first is the complement of the subspace $P^\star$ of directions invisible to every polynomial transform of the target, the second is the full index subspace when it equals the subspace $A^\star$ invisible to every analytic transform. A direction in $A^\star$ is not learned even though the same batch is reused arbitrarily many times.
- The source's theorem is stated in the proportional limit with batch size proportional to $d$ and a finite number of steps; the batch is the same at the first and second steps, so the two gradient evaluations are not independent and the second can exploit the correlation left by the first. The source contrasts this with one-pass algorithms in Section 3.3.
- The source writes the width as `p`, the input as `z`, the first-layer matrix as $W$, the number of target directions as `k`, and the batch ratio as `\alpha`; this note uses the wiki's width $m$ in prose, keeps the wiki's $n$ and $d$, and leaves the source's symbols in the quotation.
- The source notes that its negative result requires the whole teacher subspace to lie in $A^\star$, and discusses in Appendix A.6 the more general case where learning some directions outside $P^\star$ can affect the learning of other target directions at later steps.
