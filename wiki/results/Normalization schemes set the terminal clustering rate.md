---
type: result
summary: "Under symmetric orthogonal initialization with identity weights, the terminal clustering speed is exponential for Post-LN, cubic-polynomial for Pre-LN, Mix-LN and Peri-LN, and stretched-exponential for sqrt-scaling."
rigor: proved
kind: theorem
provenance: published
source: "[[karagodin2025normalization]]"
locator: "Theorem 4.1"
assumes: ["[[Normalized attention dynamics]]", "[[Identity query, key and value matrices]]", "[[Symmetric orthogonal token initialization]]", "[[At least as many dimensions as tokens]]"]
shows: ["[[Token clustering]]"]
independent-of: [target, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Token dynamics as interacting particles]]"]
review: draft
---

Consider the [[Normalized attention dynamics|normalized attention dynamics]] with $Q = C = V = I_d$ initialized at a [[Symmetric orthogonal token initialization|symmetric orthogonal configuration]]. For all $t > 0$ the cosine similarity $\gamma(t) = \langle z_j(t), z_k(t) \rangle$ is the same for every pair $j \neq k$, and its initial and terminal rates are:

| scheme | $\dot\gamma(t)$ as $t \to 0$ | $\dot\gamma(t)$ as $t \to \infty$ |
| --- | --- | --- |
| Post-LN | $\dfrac{2}{\exp(\beta)+N-1}$ | $c\exp(-2t)$ |
| Pre-LN | $\dfrac{2}{r_0(\exp(\beta)+N-1)}$ | $c/t^{3}$ |
| Mix-LN | $\dfrac{2}{\exp(\beta)+N-1}$ | $c/t^{3}$ |
| Peri-LN | $\dfrac{2}{r_0\sqrt{\exp(2\beta)+N-1}}$ | $c/t^{3}$ |
| nGPT | $\dfrac{2\alpha_0}{\sqrt{\exp(2\beta)+N-1}}$ | $c\,\alpha_t$ times the exponential of minus twice the running integral of the scale |
| sqrt-scaling | $\dfrac{2}{\exp(\beta)+N-1}$ | $c\,\exp(-4\sqrt{t})/\sqrt{t}$ |

Here $c > 0$ may change from line to line. Thus Pre-LN, Mix-LN and Peri-LN have a polynomial terminal slowdown, Post-LN decays exponentially, and sqrt-scaling decays faster than any polynomial but slower than exponential.

> [!notation]
> - $\gamma(t)$ — the common pairwise cosine similarity of token directions at time $t$.
> - $\alpha_0$ — the initial value of the trainable nGPT scale.
> - $c$ — a positive constant that may change from line to line.

```quote
#### Theorem 4.1 .

Consider the normalized attention dynamics (NA) with $Q=K=V=I_{d}$ initialized at a symmetric orthogonal configuration, i.e. $\langle\theta_{j}(0),\theta_{k}(0)\rangle=\delta_{jk}$ and $r_{j}(0)=r_{0}$ for all $j$. Then, for all $t>0$, the cosine similarity $\gamma(t)=\langle\theta_{j}(t),\theta_{k}(t)\rangle$ remains constant across all pairs $j\neq k$ and $\dot{\gamma}(t)$ for $t\to 0$ and $t\to\infty$ is given by

$t\to 0$
$t\to\infty$

Post-LN
$\displaystyle\frac{2}{e^{\beta}+n-1}$
$\displaystyle Ce^{-2t}$

Pre-LN
$\displaystyle\frac{2}{r_{0}(e^{\beta}+n-1)}$
$C/t^{3}$

Mix-LN
$\displaystyle\frac{2}{e^{\beta}+n-1}$
$C/t^{3}$

Peri-LN
$\displaystyle\frac{2}{r_{0}\sqrt{e^{2\beta}+n-1}}$
$C/t^{3}$

nGPT
$\displaystyle\frac{2\alpha_{0}}{\sqrt{e^{2\beta}+n-1}}$
$C\displaystyle\alpha_{t}e^{-2\int_{C}^{t}\alpha_{s}ds}$

sqrt-scaling
$\displaystyle\frac{2}{e^{\beta}+n-1}$
$\displaystyle C\frac{e^{-4\sqrt{t}}}{\sqrt{t}}$

where $C>0$ may change from line to line.
```

## Remarks

- The source reads this as the reason Pre-LN makes better use of depth: its clustering is slower at late times, so token representations keep changing across more layers and resist representation collapse ([[karagodin2025normalization]]).
- The theorem is for the symmetric orthogonal initialization where all pairwise inner products coincide; the next result shows that the same exponential versus polynomial distinction holds locally in a narrow cone ([[karagodin2025normalization]]).
