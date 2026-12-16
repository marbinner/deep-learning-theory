---
type: definition
kind: object
aliases: [Over-realized sparse coding loss]
summary: "The population squared reconstruction error of a dictionary when each measurement is approximated by the least-squares fit with at most k nonzero coefficients."
axis: objective
source: "[[chidambaram2023hiding]]"
locator: "Section 3, Eq. (3.1)"
review: draft
---

For a dictionary $\mathbf{B} \in \mathbb{R}^{d \times q}$ and sparsity $k$, the **sparse coding reconstruction loss** is

$$\mathcal{R}(\mathbf{B},k) = \mathbb{E}_y\left[\min_{\lVert \hat{z} \rVert_0 \le k} \lVert y - \mathbf{B}\hat{z} \rVert^2\right],$$

where the expectation is over measurements $y$ from the data-generating process and the inner minimum is over all coefficient vectors $\hat{z}$ with at most $k$ nonzero entries. The source studies the over-realized regime, where the learned dictionary $\mathbf{B}$ has more columns $q$ than the ground-truth dictionary $A$.

```quote
Having established the necessary background, we now present our main results. Our first result shows that minimizing the population reconstruction loss with a hard-sparsity constraint can lead to learning a dictionary $\mathbf{B}$ that is far from the ground truth. We specifically work with the loss defined as:

$\displaystyle \mathcal{R}(\mathbf{B},k)=\mathbb{E}_{y}\left[\min_{\norm{\hat{z}}_{0}\leq k}\norm{y - B \hat{z}}^{2}\right]$

(3.1)
```

> [!notation]
> - $\mathbf{B}$ — the learned dictionary, of size $d \times q$ in the over-realized setting; the source writes `B`.
> - $A$ — the ground-truth dictionary, of size $d \times N$.
> - $N$ — the number of atoms of the ground-truth dictionary; the source writes `p`.
> - $q$ — the number of columns of the learned dictionary.
> - $\hat{z}$ — a coefficient vector with at most $k$ nonzero entries.
> - $\mathcal{R}(\mathbf{B},k)$ — the population reconstruction loss of dictionary $\mathbf{B}$; the source writes `L(B,k)`.

## Remarks
