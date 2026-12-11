---
type: assumption
summary: The inputs have a finite fourth moment and a second moment matrix that is strictly positive definite.
axis: data
source: "[[jain2017markov]]"
locator: "Section 1, Assumptions"
review: draft
---

The inputs $x \in \mathbb{R}^d$ have a finite fourth moment, and their second moment matrix

$$Q := \mathbb{E}\left[ x x^\top \right]$$

is strictly positive definite. Write $\mu$ for the smallest eigenvalue of $Q$, and $c$ for the smallest constant such that

$$\mathbb{E}\left[ \lVert x \rVert^2 x x^\top \right] \preceq c^2 Q .$$

The condition fixes the second moment matrix and bounds the fourth moment relative to it; it does not require the coordinates of $x$ to be independent or to have unit variance.

```quote
Assumptions. Assume the fourth moment of $x$ is finite. Denote the second moment matrix of $x$ as $\displaystyle H:=\mathbb{E}[xx^{\top}]\,,$ and suppose $H$ is strictly positive definite with minimal eigenvalue: $$\mu:=\sigma_{\min}(H)\,.$$ Define $R^{2}$ as the smallest value which satisfies: $$\mathbb{E}[\|x\|^{2}xx^{\top}]\preceq R^{2}\mathbb{E}[xx^{\top}]\,.$$ This implies $\mathrm{Tr}(H)=\mathbb{E}\|x\|^{2}\leq R^{2}$.
```

> [!notation]
> - $Q$ — the second moment matrix of the inputs, the expectation of $x x^\top$.
> - $\mu$ — the smallest eigenvalue of $Q$.
> - $c$ — the smallest constant such that the fourth-moment matrix of the inputs is bounded by $c^2 Q$ in the positive semi-definite order.

## Remarks

- Every input of norm at most $c$ meets the fourth-moment bound with that $c$; a distribution with unbounded support meets it when its fourth moment is finite, with the $c$ that the bound defines.
- The condition is weaker than [[Isotropic features with independent entries]] in what it says about the covariance: it allows any strictly positive definite second moment matrix and correlated coordinates, and it needs a finite fourth moment where that condition needs a moment of order slightly above four.
- The strict positive definiteness of $Q$ is what makes the least squares optimum unique; it excludes inputs confined to a proper subspace.