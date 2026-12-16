---
type: result
summary: "With tied query, key and value matrices and a standard Gaussian initial token sample, Pre-LN, Mix-LN and Peri-LN either cluster token directions or have the minimum liminf of their radial growth rate equal zero."
rigor: proved
kind: theorem
provenance: published
source: "[[karagodin2025normalization]]"
locator: "Theorem 3.1 and Corollary 3.2"
assumes: ["[[Normalized attention dynamics]]", "[[Tied query, key and value matrices]]", "[[Standard Gaussian token initialization]]"]
independent-of: [target, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Token dynamics as interacting particles]]"]
review: draft
---

Consider the [[Normalized attention dynamics|normalized attention dynamics]] with tied query, key and value matrices $V = Q^\top C = C^\top Q$ ([[Tied query, key and value matrices]]), of which $Q = C = V = I_d$ is a special case, and a standard Gaussian initial token configuration $x_j(0) = r_j(0)z_j(0)$ ([[Standard Gaussian token initialization]]). Then with probability one either the directions synchronize to one cluster or the minimum over tokens of the liminf of their radial growth rate is zero:

$$\mathbb{P}\left[\{\text{tokens } z_j \text{ synchronize to one cluster}\} \cup \left\{\min_{j \in [N]} \liminf_{t \to \infty} \dot r_j(t) = 0\right\}\right] = 1.$$

For Pre-LN and Peri-LN with $N \le \exp(\beta)$, the second alternative cannot occur and synchronization is unconditional (Corollary 3.2). The source states that the theorem also extends from identity weights to tied matrices with $V = Q^\top C = C^\top Q$.

```quote
#### Theorem 3.1 .

Consider the normalized attention dynamics (NA) with $Q=K=V=I_{d}$. Then for uniformly sampled initializations $\Theta(0)\in({\mathcal{S}}^{d-1})^{\otimes n}$ Post-LN, nGPT, sqrt-scaling cluster asymptotically

$$\mathbb{P}[\{\textrm{tokens synchronize to 1 cluster}\}]=1,$$

whereas for a standard Gaussian sample of $X(0):=r(0)\cdot\Theta(0)$ with $\Theta(0)\in({\mathcal{S}}^{d-1})^{\otimes n},r(0)\in\mathbb{R}^{\otimes n}$ for Pre-LN, Mix-LN, Peri-LN one has

$$\mathbb{P}[\{\textrm{tokens $\theta_{j}$ synchronize to 1 cluster}\}\cup\{\min_{j\in[n]}\liminf_{t\to\infty}\dot{r}_{j}(t)=0\}]=1.$$

In fact, this result holds not only for $Q^{t}=K^{t}=V^{t}=I_{d}$ but more generally for $Q^{t}=Q,K^{t}=K$, and $V^{t}=V=Q^{\top}K=K^{\top}Q$ as in Sander et al. (2022). The second condition on the magnitude growth can be traced with Table 2 definition to work with further. For example, we immediately get the following.
[...]
#### Corollary 3.2 .

For Pre-LN, Peri-LN with $n\leq e^{\beta}$ we have unconditional synchronization.
```

## Remarks

- In this branch the source proves the disjunction and not unconditional clustering: if the directions do not synchronize, $\min_{j \in [N]} \liminf_{t \to \infty} \dot r_j(t) = 0$.
- The source proves unconditional synchronization for Pre-LN and Peri-LN when $N \le \exp(\beta)$ by combining Corollary 3.2 with the radial equation of Table 2 ([[karagodin2025normalization]]).
