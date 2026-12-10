---
type: result
summary: Any random vector can be transformed so that its components are independent and standard Gaussian, so a nonlinear latent-variable model with an unconditional prior is not identifiable.
rigor: proved
kind: theorem
provenance: published
source: "[[khemakhem2020variational]]"
locator: "Section 2.3 and Theorem 5, Appendix D.2"
assumes: ["[[The mixing function is nonlinear and injective]]"]
excludes: ["[[Identifiability of a model]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
review: draft
---

Let $z$ be a random vector of any distribution on $\mathbb{R}^r$. There is a transformation $g : \mathbb{R}^r \to \mathbb{R}^r$ such that the components of $g(z)$ are independent and each has a standard Gaussian distribution, and $g_1(z)$ is a monotone transformation of $z_1$ alone.

Applied to a latent-variable model whose mixing function is [[The mixing function is nonlinear and injective|nonlinear and injective]], the theorem says that the same distribution of the observations arises from infinitely many choices of those latents, whatever their prior distribution: take any transform of the latents and compose it with the mixing function. Such a model is therefore not [[Identifiability of a model|identifiable]]: the data cannot single out the latents that generated them.

```quote
Let $\mathbf{z}$ be a $d$-dimensional random vector of any distribution. Then there exists a transformation $\mathbf{g}:\mathbb{R}^{d}\rightarrow\mathbb{R}^{d}$ such that the components of $\mathbf{z}^{\prime}:=\mathbf{g}(\mathbf{z})$ are independent, and each component has a standardized Gaussian distribution. In particular, $z_{1}^{\prime}$ equals a monotonic transformation of $z_{1}$. [...] We show rigorously in Supplementary Material D that, in fact, models with any form of unconditional prior $p_{\bm{\theta}}(\mathbf{z})$ are unidentifiable.
```

> [!notation]
> - $z$ — the latent variable.
> - $g$ — the transformation from the latent space to the observation space.
> - $r$ — the dimension of the latent space.

## Proof

In the source, Appendix D.2, where the theorem is adapted from Hyvärinen and Pajunen (1999). The construction is iterative and reminiscent of Gram-Schmidt: given variables that are already independent, a new variable is transformed into one that is independent of them, so no true component is singled out.

## Remarks

The source attributes the result to Hyvärinen and Pajunen (1999) and states it as Theorem 5 in Appendix D.2; this note takes the statement and the attribution from that passage. The paper applies it to deep latent-variable models with an unconditional prior and concludes that they are unidentifiable, which is the statement's setting here.

The theorem is not a statement about a particular model of learning: it holds for any distribution of the random vector and for any dimension, and it is used only to show that independence of the components is not enough to identify them.
