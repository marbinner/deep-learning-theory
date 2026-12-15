---
type: definition
kind: property
summary: A family of finite approximating classes whose minimax error tends to zero while the number of bits needed to describe an approximant stays within a constant factor of the minimax code length.
source: "[[ou2024three]]"
locator: "Definition 2.3"
review: draft
---

For a metric space $(\mathcal{M},\delta)$, a target class $\mathcal{T}\subseteq\mathcal{M}$, the [[Minimax approximation error|minimax approximation error]] $\mathcal{A}$, and a finite approximating class $\mathcal{G}$, the **memory redundancy** is

$$r(\mathcal{T},\mathcal{G},\delta):=\frac{\lceil\log|\mathcal{G}|\rceil}{1+c(\mathcal{A}(\mathcal{T},\mathcal{G},\delta),\mathcal{T},(\mathcal{M},\delta))},$$

where $c(\xi,\mathcal{T},(\mathcal{M},\delta))$ is the smallest number of bits of an encoder-decoder pair that approximates every element of $\mathcal{T}$ to uniform error at most $\xi$. A family $\{\mathcal{G}_{i}\}_{i\in\mathcal{I}}$ of finite subsets of $\mathcal{M}$ achieves **memory optimality** in the approximation of $\mathcal{T}$ when its minimax error tends to zero along the family and its memory redundancy is bounded above by a constant.

```quote
Let $(\mathcal{X},\delta)$ be a metric space and $\mathcal{Y}\subseteq\mathcal{X}$. We define the memory redundancy in the approximation of $\mathcal{Y}$ by a subset $\mathcal{G}\subseteq\mathcal{X}$ as [...] A family of finite subsets $\{\mathcal{G}_{i}\}_{i\in\mathcal{I}}\subseteq\mathcal{X}$ is said to achieve memory optimality in the approximation of $\mathcal{Y}$ if [...] Recall that our main focus is the minimax error $\mathcal{A}_{\infty}(\mathcal{F},\mathcal{G})$ with $\mathcal{F}=H^{1}([0,1])$ and $\mathcal{G}=\mathcal{R}_{b}^{1}(W,L)$, for $W,L,b\in\mathbb{N}$.
```

> [!notation]
> - $\mathcal{M}$ — the metric space in which the target class and the approximating classes lie; the source writes it `\mathcal{X}`.
> - $r(\mathcal{T},\mathcal{G},\delta)$ — the memory redundancy of the approximating class $\mathcal{G}$ for the target class $\mathcal{T}$ under the metric $\delta$; the source writes it `r`.
> - $\mathcal{T}$ — the target class being approximated; the source writes it `\mathcal{Y}`.
> - $\mathcal{G}_{i}$ — the member of the approximating class at index $i$.
> - $\delta$ — the metric in which approximation error and covering are measured.
> - $c(\xi,\mathcal{T},(\mathcal{M},\delta))$ — the minimax code length: the smallest number of bits of an encoder-decoder pair achieving error at most $\xi$ over $\mathcal{T}$; the source writes it `\ell`.
> - $\xi$ — the uniform error bound of the code.
> - $\mathcal{I}$ — the index set of the family.

## Remarks

- The source writes the target space as $\mathcal{X}$, the target class as $\mathcal{Y}$, the approximating subset as $\mathcal{G}$ and the minimax code length as `\ell`; it defines the code length in Definition 2.1 and the redundancy in Definition 2.3.
- The denominator uses the minimax code length, not the number of bits of the particular encoding of $\mathcal{G}$; the redundancy is finite exactly when the natural encoding of the family costs at most a constant factor more than the information-theoretic minimum.
