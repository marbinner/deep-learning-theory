---
type: result
summary: "For an even bounded discriminator class, a generator within epsilon of the empirical optimum has excess population neural distance bounded by twice the source's Rademacher term, a sampling term, and epsilon, with no generator complexity."
rigor: proved
kind: theorem
provenance: published
source: "[[zhang2017discrimination]]"
locator: "Theorem 3.1"
assumes: ["[[Even and uniformly bounded discriminator class]]", "[[Independent samples from a distribution]]", "[[Generator is within epsilon of the empirical optimum]]"]
uses: ["[[Neural net distance]]", "[[Rademacher complexity (definition)]]"]
independent-of: [target, initialization, objective, regime]
quantity: ["[[Neural net distance]]"]
about: ["[[Generalization against a learned discriminator]]", "[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let $\mathcal{F}$ be an [[Even and uniformly bounded discriminator class|even discriminator class whose functions are bounded by Delta]], let $\hat\mu_n$ be the [[Independent samples from a distribution|empirical distribution of n independent samples]] from $\mu$, and let $\nu_n$ be a generator distribution from a family $\mathcal{Q}$ that satisfies [[Generator is within epsilon of the empirical optimum|the approximate empirical optimality condition]] with error $\varepsilon$. Then, with probability at least $1-\delta$ over the sample,

$$d_{\mathcal{F}}(\mu,\nu_n) - \inf_{\nu\in\mathcal{Q}} d_{\mathcal{F}}(\mu,\nu) \le 4\operatorname{Rad}_n(\mathcal{F}) + 2\Delta\sqrt{\frac{2\log(1/\delta)}{n}} + \varepsilon,$$

where $d_{\mathcal{F}}$ is the [[Neural net distance|integral probability metric]] of $\mathcal{F}$ and $\operatorname{Rad}_n(\mathcal{F})$ is its [[Rademacher complexity (definition)|Rademacher complexity]] on $n$ examples. No complexity term of the generator family $\mathcal{Q}$ appears in the bound.

> [!notation]
> - $\mu$ — a probability distribution on $\mathbb{R}^d$.
> - $\hat\mu_n$ — the empirical distribution of $n$ independent draws from $\mu$.
> - $\mathcal{Q}$ — the family of generator distributions.
> - $\nu_n$ — the returned generator distribution; $\nu$ is a generic element of $\mathcal{Q}$.
> - $\delta$ — the failure probability.
> - $\varepsilon$ — the empirical optimization error of $\nu_n$.
> - $\Delta$ — the uniform bound on the absolute value of discriminators in $\mathcal{F}$.

```quote
#### Theorem 3.1 .
Assume that the discriminator set ${\mathcal{F}}$ is even, i.e., $f\in{\mathcal{F}}$ implies $-f\in{\mathcal{F}}$, and that all discriminators are bounded by $\Delta$, i.e., $\|f\|_{\infty}\leq\Delta$ for any $f\in{\mathcal{F}}$.
Let $\hat{\mu}_{m}$ be an empirical measure of an i.i.d. sample of size $m$ drawn from $\mu$.
Assume $\nu_{m}\in{\mathcal{G}}$ satisfies $d_{{\mathcal{F}}}(\hat{\mu}_{m},\nu_{m})\leq\inf_{\nu\in{\mathcal{G}}}d_{{\mathcal{F}}}(\hat{\mu}_{m},\nu)+\epsilon$.
Then with probability at least $1-\delta$, we have
$$d_{{\mathcal{F}}}(\mu,\nu_{m})-\inf_{\nu\in{\mathcal{G}}}d_{{\mathcal{F}}}(\mu,\nu)\leq 2R_{m}^{(\mu)}({\mathcal{F}})+2\Delta\sqrt{\frac{2\log(1/\delta)}{m}}+\epsilon,$$
```

## Proof

In the source, the proof splits the excess population distance into twice the uniform discrepancy $d_{\mathcal{F}}(\mu,\hat\mu_m)$ plus $\varepsilon$, applies the Rademacher concentration inequality to the discrepancy, and uses the standard concentration bound on the discrepancy itself (Appendix D of [[zhang2017discrimination]]).

## Remarks

- The source writes the sample size as `m` and the generator family as `\mathcal{G}`; this note writes $n$ and $\mathcal{Q}$ because `\mathcal{G}` is the generator's sample distribution in the GAN definition.
- The source defines its symmetrized Rademacher average as `R_m^{(\mu)}(\mathcal{F}) = \mathbb{E}[\sup_{f\in\mathcal{F}} \frac{2}{m}\sum_{i=1}^m \tau_i f(X_i)]` with independent uniform signs `\tau_i`. Because $\mathcal{F}$ is even, this is twice $\operatorname{Rad}_n(\mathcal{F})$ as defined in [[Rademacher complexity (definition)]], so the source's `2R_m^{(\mu)}(\mathcal{F})` is written above as $4\operatorname{Rad}_n(\mathcal{F})$.
- The bound depends on the discriminator class through its Rademacher complexity and the uniform bound $\Delta$, and on the generator only through its empirical optimization error $\varepsilon$ and the minimum $\inf_{\nu\in\mathcal{Q}}d_{\mathcal{F}}(\mu,\nu)$.
