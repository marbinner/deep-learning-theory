---
type: result
summary: "At a one-Lipschitz critic that attains the Kantorovich–Rubinstein supremum, the gradient of the Wasserstein-1 distance in the generator's parameters is minus the expected critic gradient through the generator."
rigor: proved
kind: theorem
provenance: published
source: "[[arjovsky2017wasserstein]]"
locator: "Theorem 3"
assumes: ["[[Generative adversarial network (definition)]]", "[[The data space is compact]]", "[[The generator is locally Lipschitz in its parameters]]", "[[The Wasserstein critic is one-Lipschitz]]"]
independent-of: [target, initialization, objective, algorithm, regime]
uses: ["[[Wasserstein distance of order one]]"]
quantity: ["[[Wasserstein distance of order one]]"]
about: ["[[Learning from separated distributions]]", "[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let the data have any distribution $\mathcal{D}$ on a [[The data space is compact|compact metric space]] $\mathcal{X}$, and let the generator $g_\theta$ be [[The generator is locally Lipschitz in its parameters|locally Lipschitz in its parameters]] with a finite expected local Lipschitz constant over the latent prior, whose random variable $z$ has a density. Let $\mathcal{G}$ be the distribution of $g_\theta(z)$, and let $c$ be a [[The Wasserstein critic is one-Lipschitz|one-Lipschitz critic]] that attains the Kantorovich–Rubinstein supremum, so that

$$W_1(\mathcal{D}, \mathcal{G}) = \mathbb{E}_{x \sim \mathcal{D}}[c(x)] - \mathbb{E}_{z}[c(g_\theta(z))].$$

Then

$$\nabla_\theta W_1(\mathcal{D}, \mathcal{G}) = -\mathbb{E}_{z}\left[\nabla_\theta c(g_\theta(z))\right]$$

when both terms are well-defined.

```quote
Let $\mathbb{P}_{r}$ be any distribution. Let $\mathbb{P}_{\theta}$ be
the distribution of $g_{\theta}(Z)$ with $Z$ a random
variable with density $p$ and $g_{\theta}$
a function satisfying assumption 1.
Then, there is a solution $f:\mathcal{X}\rightarrow\mathbb{R}$
to the problem

$$\max_{\|f\|_{L}\leq 1}\mathbb{E}_{x\sim\mathbb{P}_{r}}[f(x)]-\mathbb{E}_{x\sim\mathbb{P}_{\theta}}[f(x)]$$

and we have

$$\nabla_{\theta}W(\mathbb{P}_{r},\mathbb{P}_{\theta})=-\mathbb{E}_{z\sim p(z)}[\nabla_{\theta}f(g_{\theta}(z))]$$

when both terms are well-defined.
```

> [!notation]
> - $W_1$ — the 1-Wasserstein distance between the data distribution and the distribution of the generator's samples, as in [[Wasserstein distance of order one]].

## Proof

In the source, Theorem 3 and Appendix C. Since the data space is compact, the Kantorovich–Rubinstein duality attains its supremum at some one-Lipschitz function $c$, with $W_1(\mathcal{D}, \mathcal{G}) = \mathbb{E}_{x \sim \mathcal{D}}[c(x)] - \mathbb{E}_{z}[c(g_\theta(z))]$. The envelope theorem gives $\nabla_\theta W_1(\mathcal{D}, \mathcal{G}) = \nabla_\theta \mathbb{E}_{x \sim \mathcal{D}}[c(x)] - \nabla_\theta \mathbb{E}_{z}[c(g_\theta(z))]$; the first term does not depend on $\theta$, and the finite expected local Lipschitz constant of $g_\theta$ lets dominated convergence exchange the gradient with the expectation in the second term.

## Remarks

- The source writes the critic as `f`, the data and generator distributions as `P_r` and `P_{\theta}`, and the distance as `W`; this note writes $c$, $\mathcal{D}$, $\mathcal{G}$ and $W_1$.
- The theorem is about the 1-Wasserstein distance, not about a particular training algorithm: the critic $c$ is any function attaining the supremum over the full class of one-Lipschitz functions. The source notes, after Eq. (2), that if the supremum is attained only over a parameterized family of $K$-Lipschitz functions, the expression gives $K$ times the distance and an approximation up to capacity; the paper calls that attainment for a parameterized family a strong assumption akin to consistency of an estimator.
- The formula gives the gradient of the distance through the critic's gradient at the generator's samples. It does not state a direction for that gradient when the data and generator supports are disjoint; after Theorem 3 the source approximates the supremum, already taken over one-Lipschitz functions in Eq. (2), by training a neural network critic $f_w$ with weights in a compact parameter space.
- The source's proof uses the compactness of the data space to attain the supremum and the finite expected local Lipschitz constant of the generator to differentiate under the expectation.
