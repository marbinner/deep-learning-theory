---
type: result
summary: "The same fresh-sample bound for an F-divergence holds simultaneously for the K generators visited during training when log K <= p, so real examples need not be redrawn at every iteration."
rigor: proved
kind: corollary
provenance: published
source: "[[arora2017generalization]]"
locator: "Corollary 3.1"
assumes: ["[[Bounded Lipschitz measuring function]]", "[[Discriminator class Lipschitz in its parameters]]", "[[Independent samples from a distribution]]", "[[Few training iterations relative to the parameter count]]"]
uses: ["[[F-divergence with a measuring function]]", "[[F-divergence with a parametric discriminator class generalizes from fresh samples]]"]
independent-of: [target, initialization, regime]
quantity: ["[[F-divergence with a measuring function]]"]
about: ["[[Generalization against a learned discriminator]]", "[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Keep the setting of [[F-divergence with a parametric discriminator class generalizes from fresh samples]]: $\mu$ is the data distribution and $\hat\mu_n$ is its empirical version on $n$ examples, $\psi$ is a [[Bounded Lipschitz measuring function|bounded Lipschitz measuring function]], $\mathcal{F}$ is a [[Discriminator class Lipschitz in its parameters|parameter-Lipschitz p-parameter discriminator class]], and the training has $K$ generators $G^{(1)},\dots,G^{(K)}$ with [[Few training iterations relative to the parameter count|log K <= p]]. Let $\nu_t$ be the distribution of $G^{(t)}$ and let $\hat\nu_t$ be its empirical version with fresh samples drawn after the generator at iteration $t$ is fixed. Then there is a universal constant $c$ such that, when $n$ satisfies the same condition as in the theorem, with probability at least $1-\exp(-p)$, for every $t=1,\dots,K$,

$$\bigl\lvert d_{\mathcal{F},\psi}(\mu,\nu_t) - d_{\mathcal{F},\psi}(\hat\mu_n,\hat\nu_t) \bigr\rvert \le \varepsilon .$$

> [!notation]
> - $\nu_t$ — the distribution of the generator $G^{(t)}$ at iteration $t$.
> - $\hat\nu_t$ — an empirical distribution of fresh samples from $\nu_t$.
> - $\varepsilon$ — the additive error of the bound.

```quote
#### Corollary 3.1 .
In the setting of Theorem 3.1, suppose $G^{(1)},G^{(2)},...,G^{(K)}$ ($\log K\ll d$) be the $K$ generators in the $K$ iterations of the training, and assume $\log K\leq p$. There is a some universal constant $c$ such that when $m\geq\frac{cp\Delta^{2}\log(LL_{\phi}p/\epsilon)}{\epsilon^{2}}$, with probability at least $1-\exp(-p)$, for all $t\in[K]$,
$\displaystyle\left|d_{\mathcal{F},\phi}(\mathcal{D}_{real},\mathcal{D}_{G^{(t)}})-d_{\mathcal{F},\phi}(\hat{\mathcal{D}}_{real},\hat{\mathcal{D}}_{G^{(t)}})\right|\leq\varepsilon\,.$
The key observation here is that the objective is separated into two parts and the generator is not directly related to $\mathcal{D}_{real}$. So even though we don’t have fresh examples, the generalization bound still holds. Detailed proof appears in Appendix B.1.
```

## Proof

In the source, the proof applies the uniform bound over the discriminator class to the fixed data distribution once, and to each generator distribution with fresh generated samples, then takes a union bound over the $K$ iterations (Appendix B.1 of [[arora2017generalization]]).

## Remarks

- The source's phrase "even though we don't have fresh examples" refers to the real data examples, whose empirical distribution `\hat{\mathcal{D}}_{real}` is fixed across the iterations; the proof draws fresh samples from each generator distribution (Appendix B.1). The statement above says so explicitly.
- The condition $\log K \le p$ is what makes the union bound over $K$ generators fit inside the same probability $1-\exp(-p)$.
