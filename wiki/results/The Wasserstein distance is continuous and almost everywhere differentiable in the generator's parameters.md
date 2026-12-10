---
type: result
summary: On a compact data space, the Wasserstein-1 distance from the data to the generator's distribution is continuous in the generator's parameters, and differentiable almost everywhere when the generator is locally Lipschitz in them.
rigor: proved
kind: theorem
provenance: published
source: "[[arjovsky2017wasserstein]]"
locator: "Theorem 1, item 2"
assumes: ["[[Generative adversarial network (definition)]]", "[[The data space is compact]]", "[[The generator is locally Lipschitz in its parameters]]"]
independent-of: [target, objective, initialization, algorithm, regime]
about: ["[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let the data have distribution $\mathcal{D}$ on a [[The data space is compact|compact metric space]] $\mathcal{X}$, let $z$ be drawn from a prior on $\mathcal{Z}$, and let $g_\theta(z)$ be the sample of a [[Generative adversarial network (definition)|generator]] with parameters $\theta$, whose distribution is $\mathcal{G}_\theta$. Write $W_1(\mathcal{D}, \mathcal{G}_\theta)$ for the 1-Wasserstein distance between the data and the generator's distribution. If the generator is [[The generator is locally Lipschitz in its parameters|locally Lipschitz in its parameters]] with a finite expected local Lipschitz constant, then $W_1(\mathcal{D}, \mathcal{G}_\theta)$ is continuous everywhere in $\theta$ and differentiable almost everywhere.

> [!notation]
> - $W_1$ — the 1-Wasserstein distance between the data distribution and the distribution of the generator's samples.

```quote
If $g$ is locally Lipschitz and satisfies regularity assumption 1, then $W(\mathbb{P}_{r},\mathbb{P}_{\theta})$ is continuous everywhere, and differentiable almost everywhere.
```

## Proof

In the source, Theorem 1 and Appendix C, from the coupling that defines the distance: the distance is at most the expected distance between the generator's outputs at the two parameter values, and local Lipschitzness bounds that by $L(\theta)\lVert \theta - \theta' \rVert$; Rademacher's theorem then gives differentiability almost everywhere.

## Remarks

- The source writes the distance as `W`; it is the 1-Wasserstein distance of [[Wasserstein distance|this wiki's definition]] with the exponent one, whose cost is the distance moved rather than its square.
- The source states the same theorem with continuity alone in its first item, for a generator that is continuous in its parameters; local Lipschitzness is stronger than continuity, so the condition here covers both.
- The paper's third item says that the same statements are false for the Jensen–Shannon divergence and for the Kullback–Leibler divergences, and its Example 1 gives a family on a line that converges in Wasserstein distance and not in the others.
- The theorem is about the distance as a function of the generator's parameters. The [[Generative adversarial game (definition)|training objective]] of the Wasserstein GAN replaces the distance with the supremum over a family of critics, and the source's Theorem 3 states that the gradient of the distance is minus the expectation of the gradient of the optimal critic through the generator; neither statement says that the critic found by training attains the supremum.
