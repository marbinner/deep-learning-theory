---
type: result
kind: theorem
summary: "Under a restricted-isometry ground-truth dictionary and Gaussian noise, a sufficiently over-realized learned dictionary can have smaller reconstruction loss than the ground truth yet nonzero recovery error."
rigor: proved
provenance: published
source: "[[chidambaram2023hiding]]"
locator: "Theorem 3.2"
assumes: ["[[Sparse coding reconstruction loss]]", "[[Over-realized sparse coding with restricted-isometry dictionary and Gaussian noise]]"]
independent-of: [target, architecture, initialization, algorithm]
about: ["[[Masked prediction theory]]"]
review: draft
---

Assume the data follow [[Over-realized sparse coding with restricted-isometry dictionary and Gaussian noise]], and let $\mathcal{R}(\mathbf{B},k)$ be the [[Sparse coding reconstruction loss]]. Define

$$\Lambda(z) = \inf\left\{t \ge 0 : \mathbb{P}_z(\lVert z \rVert \ge t) \le \frac{1}{d}\right\}.$$

Then for $q = \Omega\!\left(N^2\max(d\sigma^2,\Lambda(z)^2)/\sigma^2\right)$, there exists a learned dictionary $\mathbf{B}\in\mathbb{R}^{d\times q}$ such that

$$\mathcal{R}(\mathbf{B},k) \le \mathcal{R}(A,k) - \Omega(k\sigma^2)$$

and the recovery error of $\mathbf{B}$ — the average squared distance from each ground-truth atom to its closest learned atom up to sign — is $\Omega(\sigma^2)$. The source writes the number of ground-truth atoms as $p$ and the loss as $L(B,k)$.

```quote
#### Theorem 3.2 .

[Overfitting to Reconstruction Loss]
Consider the data-generating model in Assumption 3.1 and define $\Lambda(z)$ to be:

$\displaystyle\Lambda(z)=\inf\{t\ |\ \mathbb{P}_{z}(\norm{z}\geq t)\leq 1/d\}.$

(3.2)

Then for $q=\Omega(p^{2}\max(d\sigma^{2},\Lambda(z)^{2})/\sigma^{2})$, there exists a $B\in R^{d\times q}$ such that $L(B,k)\leq L(A,k)-\Omega(k\sigma^{2})$ and $d_{R}(A,B)=\Omega(\sigma^{2})$.
```

> [!notation]
> - $\mathbf{B}$ — the learned dictionary, of size $d \times q$; the source writes `B`.
> - $A$ — the ground-truth dictionary, of size $d \times N$.
> - $N$ — the number of ground-truth atoms; the source writes `p`.
> - $q$ — the number of columns of the learned dictionary.
> - $\mathcal{R}$ — the sparse coding reconstruction loss; the source writes `L`.
> - $\Lambda(z)$ — the $1/d$-quantile of the code norm: the smallest $t$ with $\mathbb{P}_z(\lVert z \rVert \ge t) \le 1/d$.

## Proof

The source proves the theorem in Appendix A.1 of [[chidambaram2023hiding]]. It first lower-bounds the gap between the losses $L(A,k)$ and $L(A,2k)$ and then constructs $\mathbf{B}$ so that its columns form an $\varepsilon$-net of the $2$-sparse combinations of columns of $A$; a $k$-sparse combination of them then approximates any $2k$-sparse combination of columns of $A$, and the additional capacity of $\mathbf{B}$ allows it to fit part of the noise, lowering the population reconstruction loss while the learned atoms stay far from the ground-truth ones.

## Remarks

- The result explains why the standard reconstruction objective can prefer an over-realized learned dictionary to the ground-truth dictionary: the extra columns can absorb noise in the measurements, and the population loss rewards this because the noise is in the reconstruction target.
- It does not depend on the distribution of the code $z$ beyond the moment quantity $\Lambda(z)$, so it holds even when the signal norm is arbitrarily large (Section 3 of [[chidambaram2023hiding]]).
- Under a bounded-code assumption the over-realization requirement simplifies to $q = \Omega(N^2 d)$ (Corollary 3.4 of [[chidambaram2023hiding]]).
