---
type: assumption
summary: At each step the discriminator maximizes the game exactly for the current generator and the generator takes one gradient step in that direction.
axis: algorithm
source: "[[li2018limitations]]"
locator: "Section 3, Eq. (8)"
review: draft
---

At each step of the optimal-discriminator dynamics, the discriminator is chosen to maximize the game exactly for the current generator, and the generator takes one gradient step in that direction.

```quote
Formally, given $\widehat{\mu}^{(0)}$ and a stepsize $\eta_{g}$, and a true distribution $G_{\mu^{*}}\in\mathcal{G}$, the optimal discriminator dynamics for $G_{\mu^{*}},\mathcal{G},\mathcal{D}$ starting at $\widehat{\mu}^{(0)}$ are given iteratively as

$\displaystyle\ell^{(t)},r^{(t)}$
$\displaystyle=\argmax_{\ell,r}L{(\widehat{\mu}^{(t)},\ell,r)}\;,$

(7)

$\displaystyle\widehat{\mu}^{(t+1)}$
$\displaystyle=\widehat{\mu}^{(t)}-\eta_{g}\nabla_{\mu}L(\widehat{\mu}^{(t)},\ell^{(t)},r^{(t)})\;,$

(8)

where the maximum is taken over $\ell,r$ which induce two disjoint intervals.
```
