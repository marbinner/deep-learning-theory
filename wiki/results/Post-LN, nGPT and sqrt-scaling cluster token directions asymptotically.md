---
type: result
summary: "With tied query, key and value matrices and uniformly sampled initial token directions, Post-LN, nGPT and sqrt-scaling cluster token directions to one point with probability one."
rigor: proved
kind: theorem
provenance: published
source: "[[karagodin2025normalization]]"
locator: "Theorem 3.1"
assumes: ["[[Normalized attention dynamics]]", "[[Tied query, key and value matrices]]", "[[Initial tokens uniform on the sphere]]"]
shows: ["[[Token clustering]]"]
independent-of: [target, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Token dynamics as interacting particles]]"]
review: draft
---

Consider the [[Normalized attention dynamics|normalized attention dynamics]] with tied query, key and value matrices $V = Q^\top C = C^\top Q$ ([[Tied query, key and value matrices]]), of which $Q = C = V = I_d$ is a special case, and with uniformly sampled initial token directions $z_1(0), \dots, z_N(0)$ on the sphere ([[Initial tokens uniform on the sphere]]). Then Post-LN, nGPT and sqrt-scaling cluster asymptotically:

$$\mathbb{P}\bigl[\{\text{tokens synchronize to one cluster}\}\bigr] = 1.$$

The source states that the theorem also extends from identity weights to tied matrices with $V = Q^\top C = C^\top Q$.

```quote
#### Theorem 3.1 .

Consider the normalized attention dynamics (NA) with $Q=K=V=I_{d}$. Then for uniformly sampled initializations $\Theta(0)\in({\mathcal{S}}^{d-1})^{\otimes n}$ Post-LN, nGPT, sqrt-scaling cluster asymptotically

$$\mathbb{P}[\{\textrm{tokens synchronize to 1 cluster}\}]=1,$$

whereas for a standard Gaussian sample of $X(0):=r(0)\cdot\Theta(0)$ with $\Theta(0)\in({\mathcal{S}}^{d-1})^{\otimes n},r(0)\in\mathbb{R}^{\otimes n}$ for Pre-LN, Mix-LN, Peri-LN one has

$$\mathbb{P}[\{\textrm{tokens $\theta_{j}$ synchronize to 1 cluster}\}\cup\{\min_{j\in[n]}\liminf_{t\to\infty}\dot{r}_{j}(t)=0\}]=1.$$

In fact, this result holds not only for $Q^{t}=K^{t}=V^{t}=I_{d}$ but more generally for $Q^{t}=Q,K^{t}=K$, and $V^{t}=V=Q^{\top}K=K^{\top}Q$ as in Sander et al. (2022). The second condition on the magnitude growth can be traced with Table 2 definition to work with further. For example, we immediately get the following.
```

## Remarks

- The source proves this branch for Post-LN, nGPT and sqrt-scaling under uniform initial directions; the remaining schemes are stated under a standard Gaussian initial token sample in [[Pre-LN, Mix-LN and Peri-LN cluster or their radial growth rate vanishes]].
- The proof uses a modulated gradient-flow structure and a Łojasiewicz argument (Section 3 of the source), and the source notes that its convergence statement comes with neither an explicit rate nor metastability guarantees (Section 5).
