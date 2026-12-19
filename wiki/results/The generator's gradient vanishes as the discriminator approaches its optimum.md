---
type: result
summary: When the data and the generator have disjoint compact supports, the gradient of the original generator objective is bounded by a constant times the distance of the discriminator from the optimal one, so it vanishes at the optimum.
rigor: proved
kind: corollary
provenance: published
source: "[[arjovsky2017towards]]"
locator: "Theorem 2.4 and Corollary 2.1"
assumes: ["[[Generative adversarial network (definition)]]", "[[Generative adversarial game (definition)]]", "[[The data and the generator have disjoint compact supports]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Generative adversarial networks]]", "[[Balancing generator and discriminator updates]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let the data and the generator of a [[Generative adversarial network (definition)|generative adversarial network]] have [[The data and the generator have disjoint compact supports|disjoint compact supports]], and let the generator be differentiable, with $\mathbb{E}_{z}\lVert \nabla_\theta g_\theta(z)\rVert^2 \le M^2$. Let $D$ be a differentiable discriminator, and let $\varepsilon$ be an upper bound on the distance $\lVert D - D^\star \rVert$, with $\lVert D - D^\star \rVert < \varepsilon$, where the norm of a function $F$ is $\lVert F \rVert = \sup_x \lvert F(x)\rvert + \lVert \nabla_x F(x)\rVert$. Then the gradient of the [[Generative adversarial game (definition)|original objective]] $\log(1 - D(g(z)))$ satisfies

$$\left\lVert \nabla_\theta \mathbb{E}_{z}\left[\log\left(1 - D(g_\theta(z))\right)\right] \right\rVert < M\frac{\varepsilon}{1 - \varepsilon},$$

so it tends to zero as $\varepsilon \to 0$.

> [!notation]
> - $\varepsilon$ — an upper bound on the distance of the discriminator from the optimal one, in the norm above.
> - $F$ — a function on the data space, the argument of the norm.
> - $M$ — the bound on the mean squared norm of the generator's Jacobian over the latent prior.

```quote
Under the same assumptions of Theorem 2.4

$$\lim_{\|D-D^{*}\|\to 0}\nabla_{\theta}\mathbb{E}_{z\sim p(z)}[\log(1-D(g_{\theta}(z)))]=0$$

This shows that as our discriminator gets better, the gradient of the generator vanishes.
```

## Proof

In the source, Theorem 2.4 and Corollary 2.1. The optimal discriminator is constant on the support of the generator when the supports are disjoint compact sets (Theorem 2.1 of the source), so $\nabla_x D^\star$ vanishes there. The chain rule and Jensen's inequality then bound the gradient by the product of the bound $M$ on the generator's Jacobian and the ratio of the distance to one minus it.

## Remarks

- On [[Balancing generator and discriminator updates]]: the theorem bounds the gradient the generator receives by $M\varepsilon/(1-\varepsilon)$, which falls to zero as $\varepsilon\to 0$: the gradient the generator receives from a discriminator near its optimum vanishes, in the setting of disjoint compact supports with the original objective. The source also states an alternative for this cost function: "either our updates to the discriminator will be inacurate, or they will vanish" (the paper's own spelling of "inaccurate"). This note links that trade-off to the balance question; the link is the note's reading, not a claim the source makes.
- The source states the bound for an approximation $D$ with $\lVert D - D^\star \rVert < \varepsilon$ and a generator with $\mathbb{E}_z\lVert \nabla_\theta g_\theta(z)\rVert^2 \le M^2$, and notes that the second condition is satisfied by a network with a uniform prior.
- The corollary says that the original objective's gradient vanishes as the discriminator improves, which the source verifies in Figure 2 (the gradient norms decay under the original cost function); for the non-saturating objective the source says it does not necessarily suffer from vanishing gradients, and proves that its gradient has infinite variance when the discriminator's error $D^\star - D$ is white noise and its gradient error $\nabla_x D^\star - \nabla_x D$ is another independent centered Gaussian process (Theorem 2.6); Figure 3 measures the non-saturating cost on a well-stabilized DCGAN and sees the gradient norms grow with increasing variance at every stage except once the discriminator has already converged.
- The statement is about the gradient passed to the generator from a discriminator near the optimum. It does not say that training reaches such a discriminator, nor that a small gradient stops the generator from moving: a small step in a direction that still improves the value is still a step.
