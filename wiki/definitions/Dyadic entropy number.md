---
type: definition
kind: quantity
summary: The infimal radius of a cover of a set in a Banach space by 2^q balls, the minimal uniform error of a q-bit encoding.
source: "[[mao2026neural]]"
locator: "Definition 3"
review: draft
---

Let $\mathcal{X}$ be a Banach space, $\mathcal{K}\subset\mathcal{X}$ a compact set and $q\in\mathbb{N}$ a number of bits. The **dyadic entropy number** $\rho_{q}(\mathcal{K})_{\mathcal{X}}$ is the infimum of the radii $r>0$ such that $\mathcal{K}$ can be covered by $2^{q}$ balls of radius $r$ in $\mathcal{X}$. The source calls it the metric entropy or dyadic entropy number.

```quote
Given a compact set $\mathcal{K}$ and a bit budget $m$, the minimal achievable uniform error with $m$ bits is precisely the metric entropy. [...] Let $\mathcal{X}$ be a Banach space and $\mathcal{K}\subset\mathcal{X}$. The (dyadic) entropy number is [...]
```

> [!notation]
> - $\rho_{q}(\mathcal{K})_{\mathcal{X}}$ — the dyadic entropy number of $\mathcal{K}$ in $\mathcal{X}$ at $q$ bits; the source writes it `\epsilon_m(\mathcal{K})_{\mathcal{X}}`.
> - $r$ — the covering radius of the balls in the definition.
> - $\mathcal{K}$ — the compact set of functions being encoded.
> - $q$ — the number of bits of the encoding; the source writes it `m`.

## Remarks

- The source's symbol $m$ for the bit budget conflicts with the wiki's width $m$; here the bit budget is $q$.
- Unlike [[Metric entropy of a set|the logarithm of the covering number]], the dyadic entropy number is a covering radius itself; the source shows in Proposition 2 that it equals the infimal worst-case approximation error over all encodings into $q$ bits.
