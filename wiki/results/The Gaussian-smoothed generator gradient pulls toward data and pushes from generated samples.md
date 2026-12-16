---
type: result
summary: "With Gaussian noise added to the discriminator's inputs, the original generator objective's gradient is a noise-weighted pull toward the data support minus a push from the generator's support."
rigor: proved
kind: theorem
provenance: published
source: "[[arjovsky2017towards]]"
locator: "Theorem 3.2"
assumes: ["[[Generative adversarial network (definition)]]", "[[Generative adversarial game (definition)]]", "[[Isotropic Gaussian noise is added to the inputs of the discriminator]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Learning from separated distributions]]", "[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let the data distribution $\mathcal{D}$ and the generator distribution $\mathcal{G}$ of a [[Generative adversarial network (definition)|generative adversarial network]] have supports on sets $\mathcal{M}$ and $\mathcal{P}$ respectively, and let [[Isotropic Gaussian noise is added to the inputs of the discriminator|isotropic Gaussian noise]] $\varepsilon \sim \mathcal{N}(0, \sigma^2 I_d)$ be added to the discriminator's inputs. Let $D^\star$ be the discriminator that is optimal between the noised data and generator distributions, and held fixed. Then the gradient of the [[Generative adversarial game (definition)|original objective]] with respect to the generator's parameters is

$$\nabla_\theta \mathbb{E}_{z}\left[\log\left(1 - D^\star(g_\theta(z))\right)\right] = \mathbb{E}_{z}\left[ \alpha(z)\int_{\mathcal{M}} \gamma_\varepsilon(g_\theta(z) - \xi)\nabla_\theta \lVert g_\theta(z) - \xi\rVert^2 \,\mathrm{d}\mathcal{D}(\xi) - \beta(z)\int_{\mathcal{P}} \gamma_\varepsilon(g_\theta(z) - \zeta)\nabla_\theta \lVert g_\theta(z) - \zeta\rVert^2 \,\mathrm{d}\mathcal{G}(\zeta) \right],$$

where $\alpha(z)$ and $\beta(z)$ are positive functions, and $\beta(z) > \alpha(z)$ if and only if the noised data density exceeds the noised generator density at $g_\theta(z)$, while $\beta(z) < \alpha(z)$ if and only if the noised data density is smaller there.

```quote
Let $\mathbb{P}_{r}$ and $\mathbb{P}_{g}$ be two distributions with support on $\mathcal{M}$ and $\mathcal{P}$
respectively, with $\epsilon\sim\mathcal{N}(0,\sigma^{2}I)$. Then, the gradient passed to the
generator has the form

$\displaystyle\mathbb{E}_{z\sim p(z)}$
$\displaystyle\left[\nabla_{\theta}\log(1-D^{*}(g_{\theta}(z)))\right]$

(4)

$\displaystyle=\mathbb{E}_{z\sim p(z)}\bigg[a(z)\int_{\mathcal{M}}P_{\epsilon}(g_{\theta}(z)-y)\nabla_{\theta}\|g_{\theta}(z)-y\|^{2}\operatorname{d}\!{\mathbb{P}}_{r}(y)$

$\displaystyle-b(z)\int_{\mathcal{P}}P_{\epsilon}(g_{\theta}(z)-y)\nabla_{\theta}\|g_{\theta}(z)-y\|^{2}\operatorname{d}\!{\mathbb{P}}_{g}(y)\bigg]$

where $a(z)$ and $b(z)$ are positive functions. Furthermore, $b>a$ if and only if
$P_{r+\epsilon}>P_{g+\epsilon}$, and $b<a$ if and only if $P_{r+\epsilon}<P_{g+\epsilon}$.
```

> [!notation]
> - $\mathcal{M}$ — the support of the data distribution; the source writes it the same way.
> - $\mathcal{P}$ — the support of the generator's distribution.
> - $\xi$ — a point of the data support over which the first integral integrates.
> - $\zeta$ — a point of the generator's support over which the second integral integrates.
> - $\alpha(z)$ — the positive weight of the data term at the latent vector $z$; the source writes it `a(z)`.
> - $\beta(z)$ — the positive weight of the generator term at the latent vector $z$; the source writes it `b(z)`.

## Proof

In the source, Theorem 3.2 and its proof in Section 3. The optimal discriminator between the noised distributions is the ratio of the noised data density to the sum of the two noised densities, so the gradient of $\log(1 - D^\star(g_\theta(z)))$ with respect to $\theta$ expands by the chain rule into the gradient of the log generator density minus the gradient of the log sum of the two noised densities. Writing each noised density as its convolution with the Gaussian density, moving the derivative inside the integrals over $\mathcal{M}$ and $\mathcal{P}$, and collecting the positive factors into $\alpha(z)$ and $\beta(z)$ gives the displayed identity; their ratio satisfies $\beta(z)/\alpha(z)$ equal to the ratio of the noised data density to the noised generator density at $g_\theta(z)$.

## Remarks

- The source states the theorem for distributions supported on sets $\mathcal{M}$ and $\mathcal{P}$ without requiring them to be disjoint or compact, and the statement here keeps that generality. The disjoint compact supports of [[The data and the generator have disjoint compact supports]] are the setting of [[The generator's gradient vanishes as the discriminator approaches its optimum]], not a hypothesis of this theorem.
- The two integrals integrate the gradient of the squared distance from the generator sample to points of each support, weighted by the Gaussian density of their offset. The source reads the first term as driving samples toward points of the data support and the second as driving them away from high-probability generator samples, with weights that depend on the probability and distance of the points.
- The source writes both integration variables as `y`, the wiki's symbol for a label; this note writes them $\xi$ and $\zeta$. It also writes the optimal discriminator as `D^*`, the noised data and generator distributions as `P_{r+\epsilon}` and `P_{g+\epsilon}`, the noise density as `P_{\epsilon}`, and the two positive weight functions as `a(z)` and `b(z)`; these are $D^\star$, the noised distributions, $\gamma_\varepsilon$, and $\alpha(z)$ and $\beta(z)$ here.
- The identity is for the original generator objective $\log(1 - D^\star(g_\theta(z)))$ at the optimal discriminator of the noised distributions. The source notes that taking gradient steps of this form alone backpropagates through the generator sample without noise, and that adding noise to the generator's own samples as well gives a gradient proportional to the gradient of the Jensen–Shannon divergence of the two noised distributions (Corollary 3.2 of the source).
- The source notes that the noise covariance changes the kernel $\gamma_\varepsilon$ and hence the notion of distance between the supports; the theorem stated here uses the isotropic Gaussian noise of its Theorem 3.2.
