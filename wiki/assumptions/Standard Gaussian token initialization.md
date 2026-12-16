---
type: assumption
axis: data
summary: "The initial token vectors form a standard Gaussian sample, with uniformly distributed directions and positive radial magnitudes."
source: "[[karagodin2025normalization]]"
locator: "Theorem 3.1"
review: draft
---

The initial token vectors $x_1(0), \dots, x_N(0)$ are a standard Gaussian sample in $\mathbb{R}^{d}$, written in polar form $x_j(0) = r_j(0)\,z_j(0)$ with directions $z_j(0) \in \mathbb{S}^{d-1}$ and radii $r_j(0) > 0$. This is the random initialization used for Pre-LN, Mix-LN and Peri-LN in the source's asymptotic clustering result.

> [!notation]
> - $N$ — the number of tokens, the particles of the flow. The source writes `n`, which this wiki reserves for the number of training examples.
> - $z_j(t)$ — the unit direction of token $j$ at time $t$; the source writes `\theta_j`.
> - $r_j(t)$ — the radial magnitude of token $j$ at time $t$.

```quote
whereas for a standard Gaussian sample of $X(0):=r(0)\cdot\Theta(0)$ with $\Theta(0)\in({\mathcal{S}}^{d-1})^{\otimes n},r(0)\in\mathbb{R}^{\otimes n}$ for Pre-LN, Mix-LN, Peri-LN one has

$$\mathbb{P}[\{\textrm{tokens $\theta_{j}$ synchronize to 1 cluster}\}\cup\{\min_{j\in[n]}\liminf_{t\to\infty}\dot{r}_{j}(t)=0\}]=1.$$
```

## Remarks

- The condition is on the data: it is the distribution of the initial tokens, not of the weight matrices.
- It differs from [[Symmetric orthogonal token initialization]], which fixes deterministic orthogonal directions and equal radii.
