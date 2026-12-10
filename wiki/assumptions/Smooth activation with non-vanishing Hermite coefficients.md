---
type: assumption
summary: The activation is smooth with bounded derivatives, and its Hermite coefficients up to the degree of the target do not vanish.
axis: architecture
source: "[[abbe2023leap]]"
locator: "Assumption 1"
review: draft
---

There is a number $\chi > 0$ such that the activation $\varphi$ is $(D+3)$-differentiable with $\lVert \varphi^{(k)} \rVert_\infty \le \chi$ for $k = 0, \dots, D+3$, and its Hermite coefficients $\mu_k(\varphi) = \mathbb{E}[\mathrm{He}_k(G)\varphi(G)]$ with $G \sim \mathcal{N}(0,1)$ satisfy $\lvert \mu_k(\varphi) \rvert > 1/\chi$ for $k = 0, \dots, D$. Here $D$ is the degree of the target: in the results that use this condition, the total degree of the target polynomial, or its largest leap.

```quote
Let $\sigma:\mathbb{R}\to\mathbb{R}$ be an activation function that satisfies the following conditions. There exists a constant $K>0$ such that $\sigma$ is $(D+3)$-differentiable with $\|\sigma^{(k)}\|_{\infty}\leq K$ for $k=0,\ldots,(D+3)$ and $|\mu_{k}(\sigma)|>1/K$ for $k=0,\ldots,D$, where $\mu_{k}(\sigma)=\mathbb{E}_{G}[{\rm He}_{k}(G)\sigma(G)]=\mathbb{E}_{G}[\sigma^{(k)}(G)]$ is the $k$-th Hermite coefficient of $\sigma$ and $G\sim{\sf N}(0,1)$.
```

> [!notation]
> - $\chi$ — the constant that bounds the activation and its derivatives from above and its non-zero Hermite coefficients from below.
> - $\mu_k$ — the $k$-th Hermite coefficient of the activation, $\mu_k(\varphi) = \mathbb{E}[\mathrm{He}_k(G)\varphi(G)]$.
> - $G$ — a standard normal random variable, over which the Hermite coefficient averages.
> - $\mathrm{He}_k$ — the $k$-th Hermite polynomial, of degree $k$.
> - $D$ — the degree of the target, up to which the activation's Hermite coefficients must not vanish.

## Remarks

- The source's `K` is this note's $\chi$: the source uses one constant for the bound above and the bound below. The note writes the constant $\chi$ because $K$ is a kernel in this wiki.
- The condition is on the activation, not on the target: it says that the activation has a non-zero Hermite coefficient at every degree up to the target's. The shifted logistic sigmoid satisfies it for almost every shift, the source notes; a polynomial activation of degree below $D$ has a zero Hermite coefficient at degree $D$.
- The source states this assumption once, for the analysis of Section 3, and every theorem after it holds under it.
