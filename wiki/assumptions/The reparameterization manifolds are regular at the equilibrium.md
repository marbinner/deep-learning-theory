---
type: assumption
summary: The manifolds of generator and discriminator parameters that represent the same functions are smooth near the equilibrium, and the discriminator detects deviations from them.
axis: architecture
source: "[[mescheder2018which]]"
locator: "Assumption III"
review: draft
---

Let $\mathcal{M}=\{v\mid\mathcal{G}_v=\mathcal{D}\}$ be the set of generator parameter vectors that reproduce the data distribution and $\mathcal{K}=\{u\mid h(u)=0\}$ the set of discriminator parameter vectors that are zero with zero input gradient on the data support, where

$$h(u)=\mathbb{E}_{x\sim\mathcal{D}}\bigl[|D_u(x)|^2+\lVert\nabla_x D_u(x)\rVert^2\bigr], \qquad g(v)=\mathbb{E}_{x\sim\mathcal{G}_v}\bigl[\nabla_u D_u(x)\bigr]\big|_{u=u^\star}.$$

Near the equilibrium $(v^\star,u^\star)$, both sets are continuously differentiable manifolds, and two non-degeneracy conditions hold: for every direction $\zeta$ outside the tangent space of $\mathcal{K}$ at $u^\star$, the second directional derivative of $h$ along $\zeta$ is nonzero; and for every direction $\xi$ outside the tangent space of $\mathcal{M}$ at $v^\star$, the directional derivative of $g$ along $\xi$ is nonzero.

```quote
#### Assumption III .

There are $\epsilon$-balls $B_{\epsilon}(\theta^{*})$ and $B_{\epsilon}(\psi^{*})$
around $\theta^{*}$ and $\psi^{*}$
so that
$\mathcal{M}_{G}\cap B_{\epsilon}(\theta^{*})$
and
$\mathcal{M}_{D}\cap B_{\epsilon}(\psi^{*})$
define $\mathcal{C}^{1}$- manifolds.
Moreover, the following holds:

- (i)

if $v\in\mathbb{R}^{n}$ is not in the tangent space
of $\mathcal{M}_{D}$ at $\psi^{*}$, then $\partial^{2}_{v}h(\psi^{*})\neq 0$.

- (ii)

if $w\in\mathbb{R}^{m}$ is not in the tangent space
of $\mathcal{M}_{G}$ at $\theta^{*}$, then $\partial_{w}g(\theta^{*})\neq 0$.
```

> [!notation]
> - $\mathcal{M}$ — the generator reparameterization manifold: all generator parameter vectors that produce the data distribution; the source writes it `\mathcal{M}_{G}`.
> - $\mathcal{K}$ — the discriminator reparameterization manifold: all discriminator parameter vectors where $h$ vanishes; the source writes it `\mathcal{M}_{D}`. the source writes them `\mathcal{M}_{G}` and `\mathcal{M}_{D}`.
> - $v$ — a generator parameter vector; the source writes it `\theta`.
> - $u$ — a discriminator parameter vector; the source writes it `\psi`.
> - $v^\star$, $u^\star$ — the equilibrium generator and discriminator parameters; the source writes them `\theta^{*}`, `\psi^{*}`.
> - $\mathcal{G}$ — the distribution of the generator's samples with parameters $v$; the source writes it `p_{\theta}`.
> - $D$ — the discriminator: the map from the data space to $[0,1]$.
> - $h(u)$ — the squared norm of the discriminator and its input gradient on the data support; the source defines it in Eq. (11).
> - $g(v)$ — the discriminator gradient averaged over the generator at the equilibrium discriminator parameters; the source defines it in Eq. (13).
> - $\xi$ — a direction in generator parameter space; the source writes it `w` in Assumption III(ii).
> - $\zeta$ — a direction in discriminator parameter space; the source writes it `v` in Assumption III(i).
> - $\varepsilon$ — the radius of the balls around the equilibrium in which the manifolds are smooth; the source writes it `\epsilon`.

## Remarks

- The source writes generator parameters as `\theta` and discriminator parameters as `\psi`; this note writes $v$ and $u$, following [[Simultaneous gradient descent]], and spells the manifold conditions in those symbols.
- Condition (i) is a regularity condition on the geometry of the discriminator manifold: it says the second derivative of $h$ detects directions normal to it. Condition (ii) says the discriminator is expressive enough to detect any deviation of the generator's distribution from the data distribution.
- The source says condition (ii) excludes the trivial case of a discriminator that is identically zero for every parameter; it is the only point where the expressiveness of the discriminator class is assumed.
- This assumption is one of the three used in [[Zero-centered gradient penalties make GAN training converge to the equilibrium manifold]]; it replaces the assumption of [[nagarajan2017locally]] that the generator and data distributions have the same support near equilibrium, which fails on lower-dimensional manifolds.
