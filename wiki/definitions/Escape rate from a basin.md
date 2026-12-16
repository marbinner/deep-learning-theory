---
type: definition
kind: quantity
aliases: [Escape rate]
summary: "The total probability flux out of the basin of attraction of a local minimum divided by the probability currently within it."
source: "[[mori2022power]]"
locator: "Section 4, Definition 4.2"
uses: ["[[Basin of attraction]]"]
review: draft
---

Consider a local minimum $\theta^\star$ of the training objective $\mathcal{L}$, and let $\mathcal{W}(\theta^\star)$ be its [[Basin of attraction|basin of attraction]] under the noiseless gradient dynamics. Let $P(\theta,t)$ be the probability density of the parameters at time $t$, with probability current density $J(\theta,t)$ satisfying the continuity equation

$$\frac{\partial P(\theta,t)}{\partial t} = -\nabla_\theta \cdot J(\theta,t).$$

Let $P^\star$ be the total probability within $\mathcal{W}(\theta^\star)$ and let $\mathcal{J}$ be the total flux of the probability current across the boundary of the basin. The **escape rate** is

$$\kappa = \frac{\mathcal{J}}{P^\star}.$$

```quote
We denote by $P^{*}$ the total probability within $\mathcal{A}_{\theta^{*}}$ and by $\mathcal{J}$ the total flux of the probability current across the boundary of $\mathcal{A}_{\theta^{*}}$. [...]

By defining the probability current density $J(\theta,t)$ via the continuity equation $\partial P(\theta,t)/\partial t=-\nabla J(\theta,t)$ for the probability distribution $P(\theta,t)$ of $\theta$ at time $t$, $\mathcal{J}$ is explicitly given by $\mathcal{J}=\int_{\mathcal{A}_{\theta^{*}}}d\theta\,\nabla\cdot J(\theta,t)=\int_{\partial\mathcal{A}_{\theta^{*}}}da\cdot J(\theta,t)$, where the second equality follows from Gauss’ law.
Here, $\partial\mathcal{A}_{\theta^{*}}$ denotes the boundary of $\mathcal{A}_{\theta^{*}}$ and $da$ is a vector representing an infinitesimal element of area of the surface.
The escape rate $\kappa$ is then defined as $\mathcal{J}/P^{*}$ [18].
```

> [!notation]
> - $P$ — the probability density of the parameters at time $t$, as in $P(\theta,t)$.
> - $P^\star$ — the total probability within the basin of attraction of $\theta^\star$.
> - $J$ — the probability current density of the diffusion.
> - $\mathcal{J}$ — the total probability flux across the boundary of the basin.
> - $\kappa$ — the escape rate.

## Remarks

- The source writes the basin as `$\mathcal{A}_{\theta^{*}}$`; this note uses the wiki's $\mathcal{W}(\theta^\star)$ from [[Basin of attraction]].
- The escape rate is the reciprocal of the mean escape time when the exit time is exponentially distributed, which is the regime in which the Kramers-type results of [[mori2022power]] and [[xie2021diffusion]] work.
- The source's footnote marker after the first sentence is omitted from the quote; the footnote only gives the surface integral and Gauss's law explicitly.
