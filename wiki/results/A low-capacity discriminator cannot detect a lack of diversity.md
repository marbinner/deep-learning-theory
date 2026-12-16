---
type: result
summary: "A p-parameter discriminator class cannot distinguish a distribution from its empirical version of support O~(p/epsilon^2): the neural net distance between them is at most epsilon with high probability, and more samples do not help."
rigor: proved
kind: corollary
provenance: published
source: "[[arora2017generalization]]"
locator: "Corollary 3.2"
assumes: ["[[Bounded Lipschitz measuring function]]", "[[Discriminator class Lipschitz in its parameters]]", "[[Independent samples from a distribution]]"]
uses: ["[[F-divergence with a measuring function]]", "[[Neural net distance]]"]
independent-of: [target, initialization, algorithm, regime]
quantity: ["[[F-divergence with a measuring function]]"]
about: ["[[Generalization against a learned discriminator]]", "[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let $\mu$ be a distribution on $\mathbb{R}^d$, let $\hat\mu_n$ be the empirical distribution of $n$ independent samples from $\mu$, let $\psi$ be a [[Bounded Lipschitz measuring function|bounded Lipschitz measuring function]], and let $\mathcal{F}$ be a [[Discriminator class Lipschitz in its parameters|parameter-Lipschitz class of p-parameter discriminators]]. There is a universal constant $c$ such that, when

$$n \ge \frac{c\,p\,\Delta^2 \log(J \kappa_\psi p/\varepsilon)}{\varepsilon^2},$$

with probability at least $1-\exp(-p)$,

$$d_{\mathcal{F},\psi}(\mu,\hat\mu_n) \le \varepsilon .$$

Thus the [[F-divergence with a measuring function|F-divergence]] with $p$-parameter discriminators cannot separate $\mu$ from its empirical version, a distribution supported on $O(p/\varepsilon^2)$ points up to logarithmic factors; the source notes that allowing the discriminator to take more samples from $\mu$ does not help, because its capacity is limited to $p$ parameters.

> [!notation]
> - $c$ — a universal constant independent of the distributions and the discriminator class.
> - $\varepsilon$ — the additive error of the empirical estimate.

```quote
#### Corollary 3.2 (Low-capacity discriminators cannot detect lack of diversity) .
Let $\hat{\mu}$ be the empirical version of distribution $\mu$ with $m$ samples. There is a some universal constant $c$ such that when $m\geq\frac{cp\Delta^{2}\log(LL_{\phi}p/\epsilon)}{\epsilon^{2}}$, we have that with probability at least $1-\exp(-p)$, $d_{\mathcal{F,\phi}}(\mu,\hat{\mu})\leq\epsilon.$
That is, the neural network distance for nets with $p$ parameters cannot distinguish between a distribution $\mu$ and a distribution with support $\tilde{O}(p/\epsilon^{2})$. In fact the proof still works if the disriminator is allowed to take many more samples from $\mu$; the reason they don’t help is that its capacity is limited to $p$.
```

## Remarks

- The source writes the sample size as `m`; this note writes $n$.
- The statement is the special case of the fresh-sample bound where one of the two distributions is the empirical distribution itself; its consequence is the opposite direction from generalization: a small discriminator class makes the empirical and population neural distances close even when the empirical distribution has far less diversity than $\mu$.
- The source says "[a]s a simple Corollary of Lemma 3.1" here, a cross-reference to its Theorem 3.1 and its supporting lemma.
