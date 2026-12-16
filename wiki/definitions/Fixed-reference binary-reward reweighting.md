---
type: definition
kind: procedure
summary: "The KL projection of a fixed reference distribution of completions onto binary reward consistency, which tilts probability toward correct completions."
axis: algorithm
source: "[[wu2025invisible]]"
locator: "Section F.1, Proposition F.1"
review: draft
---

Fix a prompt $x$, a finite set $\mathcal{Z}$ of possible completions, a reference distribution $\nu(\cdot \mid x)$ over $\mathcal{Z}$, and a binary reward $v(x,z)\in\{0,1\}$ with correct set $\mathcal{C}_x=\{z\in\mathcal{Z}:v(x,z)=1\}$ and reference correct mass $c=\nu(\mathcal{C}_x\mid x)\in(0,1)$. **Fixed-reference binary-reward reweighting** is the KL projection of $\nu$ onto distributions whose expected reward is at least $\rho$: if $\rho\le c$ the optimizer is $\nu$; if $c<\rho<1$ it is the tilted distribution

$$\nu_\beta(z\mid x)=\frac{\nu(z\mid x)\exp(\beta v(x,z))}{Z_\beta(x)},\qquad Z_\beta(x)=1-c+c\exp(\beta),\qquad \beta=\log\frac{\rho(1-c)}{c(1-\rho)}>0,$$

and for $\rho=1$ it is $\nu$ conditioned on $\mathcal{C}_x$, obtained as $\beta\to\infty$. For any finite $\beta>0$, the same tilt uniquely maximizes $\mathbb{E}_{\mu}[v(x,z)]-\beta^{-1}\operatorname{KL}(\mu\,\Vert\,\nu)$ over all distributions $\mu\ll\nu$ on $\mathcal{Z}$ (distributions assigning zero probability wherever $\nu$ does).

```quote
For a fixed question $x$, consider a finite output space $\mathcal{Y}$, a reference distribution $q$, and reward $R(x,y)\in\{0,1\}$. Let $\mathcal{C}_{x}=\{y:R(x,y)=1\}$ and assume $c=q(\mathcal{C}_{x}\mid x)\in(0,1)$. We optimize over distributions $\pi\ll q$, meaning that $\pi$ assigns zero probability wherever $q$ does, with $q$ held fixed. [...] For a target reward $\rho\in[0,1]$, consider $$\min_{\pi\ll q}\mathrm{KL}(\pi\|q)\quad\text{subject to}\quad\mathbb{E}_{\pi}[R(x,y)]\geq\rho.$$ If $\rho\leq c$, the unique optimizer is $q$. If $c<\rho<1$, the unique optimizer is $\pi_{\beta}(y\mid x)=\frac{q(y\mid x)e^{\beta R(x,y)}}{Z_{\beta}(x)},$ $Z_{\beta}(x)=1-c+e^{\beta}c,$ where $$\beta=\log\frac{\rho(1-c)}{c(1-\rho)}>0.$$ For $\rho=1$, the optimizer is $q$ conditioned on $\mathcal{C}_{x}$, obtained as $\beta\to\infty$.
```

> [!notation]
> - $z$ — a completion of the prompt $x$.
> - $\mathcal{Z}$ — the finite set of possible completions.
> - $\nu$ — the fixed reference distribution over completions of a prompt, and its tilted version $\nu_\beta$.
> - $v(x,z)$ — the binary verifier reward of a completion: $1$ if it is correct and $0$ otherwise.
> - $\mathcal{C}_x$ — the set of correct completions of prompt $x$.
> - $c$ — the reference probability mass of the correct completions, $\nu(\mathcal{C}_x\mid x)$.
> - $\mu$ — a candidate distribution over completions with $\mu\ll\nu$.
> - $\rho$ — the target expected reward of the projection.
> - $\beta$ — the reward tilt.
> - $Z_\beta(x)$ — the normalizing constant of the tilted distribution.

## Remarks

- The source writes the prompt as `x`, a completion as `y`, the reward as `R(x,y)`, the tilted distribution as `\pi_\beta` and the reference distribution as `q`; this note writes a completion $z$, reference distribution $\nu$ and tilted distribution $\nu_\beta$ because $y$ is a label, $\pi$ is the wiki's circle constant and the letter q denotes the single-sample correctness probability in [[Coverage of repeated sampling]].
- The source notes that for $\rho\le c$ the reference distribution is already feasible and uniquely attains zero divergence, and that the tilted form with finite $\beta$ maximizes the same KL-regularized objective (Section F.1).
