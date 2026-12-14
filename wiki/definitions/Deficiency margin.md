---
type: definition
kind: property
summary: The amount by which the distance of a matrix from the target falls short of the target's smallest singular value.
source: "[[arora2019convergence]]"
locator: "Definition 2"
uses: ["[[Input-output correlation matrix]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let $C \in \mathbb{R}^{c \times d}$ be a target matrix and $\mu > 0$ a constant. A matrix $W \in \mathbb{R}^{c \times d}$ has **deficiency margin** $\mu$ with respect to $C$ if

$$\lVert W - C \rVert_{\mathrm{F}} \le s_{\min} - \mu ,$$

where $s_{\min}$ is the smallest of the $\min(c,d)$ singular values of $C$.

```quote
Given a target matrix $\Phi\in{\mathbb{R}}^{d_{N}\times{d}_{0}}$ and a constant $c>0$, we say that a matrix $W\in{\mathbb{R}}^{d_{N}\times{d}_{0}}$ has deficiency margin $c$ with respect to $\Phi$ if: [...]

$$\left\|W-\Phi\right\|_{F}\leq\sigma_{min}(\Phi)-c\text{\,.}$$

Note that deficiency margin $c>0$ with respect to $\Phi$ implies $\sigma_{min}(\Phi)>0$, i.e. $\Phi$ has full rank. [...]
```

> [!notation]
> - $\mu$ — the deficiency margin: how far the distance of $W$ from $C$ falls short of the smallest singular value of $C$.
> - $s_{\min}$ — the smallest of the $\min(c, d)$ singular values of $C$.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- A positive margin forces $C$ to have full rank, since $s_{\min} > \mu > 0$.
- The point of the definition is that every matrix at least as close to $C$ as $W$ is has all its singular values at least $\mu$: if $\lVert W' - C\rVert_{\mathrm{F}} \le \lVert W - C\rVert_{\mathrm{F}}$ and $W$ has deficiency margin $\mu$, then the smallest singular value of $W'$ is at least $\mu$. The source proves this as its Claim 1.
- The source writes `c` for the margin. It is $\mu$ here because $c$ is the output dimension on the pages on deep linear networks.
- The source extends the definition to a rank-deficient target: replace $s_{\min}$ by the smallest positive singular value of $C$, and require the initial end-to-end matrix to have the same left and right null spaces as $C$. Relaxing that requirement on the initialization is a direction for future work.
