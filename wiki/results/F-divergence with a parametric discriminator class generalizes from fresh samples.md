---
type: result
summary: "An F-divergence with a p-parameter Lipschitz discriminator class is estimated within epsilon from fresh samples once each has order p log(J L_psi p/epsilon)/epsilon^2 examples, with probability at least 1-exp(-p)."
rigor: proved
kind: theorem
provenance: published
source: "[[arora2017generalization]]"
locator: "Theorem 3.1"
assumes: ["[[Bounded Lipschitz measuring function]]", "[[Discriminator class Lipschitz in its parameters]]", "[[Independent samples from a distribution]]"]
uses: ["[[F-divergence with a measuring function]]"]
independent-of: [target, initialization, algorithm, regime]
quantity: ["[[F-divergence with a measuring function]]"]
about: ["[[Generalization against a learned discriminator]]", "[[Generative adversarial networks]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let $\mu$ and $\nu$ be two distributions on $\mathbb{R}^d$. Let $\psi$ be a [[Bounded Lipschitz measuring function|bounded, Lipschitz measuring function]] and let $\mathcal{F}$ be a [[Discriminator class Lipschitz in its parameters|parameter-Lipschitz class of p-parameter discriminators]], and let $\hat\mu_n$ and $\hat\nu_n$ be [[Independent samples from a distribution|empirical distributions of n independent samples]] from $\mu$ and $\nu$. Then there is a universal constant $c$ such that, when

$$n \ge \frac{c\,p\,\Delta^2 \log(J \kappa_\psi p/\varepsilon)}{\varepsilon^2},$$

with probability at least $1-\exp(-p)$ over the draw of the two samples,

$$\bigl\lvert d_{\mathcal{F},\psi}(\hat\mu_n,\hat\nu_n) - d_{\mathcal{F},\psi}(\mu,\nu) \bigr\rvert \le \varepsilon,$$

where $d_{\mathcal{F},\psi}$ is the [[F-divergence with a measuring function|F-divergence with measuring function]] $\psi$.

> [!notation]
> - $\mu$, $\nu$ — a probability distribution on $\mathbb{R}^d$.
> - $\hat\mu_n$ — the empirical distribution of $n$ independent draws from $\mu$.
> - $\hat\nu_n$ — the empirical distribution of $n$ independent draws from $\nu$.
> - $\varepsilon$ — the additive error of the empirical estimate.
> - $c$ — a universal constant independent of the distributions and the discriminator class.

```quote
We assume that the measuring function takes values in $[-\Delta,\Delta]$ and that it is $L_{\phi}$-Lipschitz. Further, $\mathcal{F}=\{D_{v},v\in\mathcal{V}\}$ is the class of discriminators that is $L$-Lipschitz with respect to the parameters $v$. As usual, we use $p$ to denote the number of parameters in $v$.
#### Theorem 3.1 .
In the setting of previous paragraph, let $\mu,\nu$ be two distributions and $\hat{\mu},\hat{\nu}$ be empirical versions with at least $m$ samples each. There is a universal constant $c$ such that when $m\geq\frac{cp\Delta^{2}\log(LL_{\phi}p/\epsilon)}{\epsilon^{2}}$, we have with probability at least $1-\exp(-p)$ over the randomness of $\hat{\mu}$ and $\hat{\nu}$,
$$|d_{\mathcal{F},\phi}(\hat{\mu},\hat{\nu})-d_{\mathcal{F},\phi}(\mu,\nu)|\leq\epsilon.$$
```

## Proof

In the source, the proof covers the parameter set by an $\varepsilon/(8J \kappa_\psi)$-net of logarithmic size $O(p\log(J \kappa_\psi p/\varepsilon))$, applies a Chernoff bound to the bounded measuring function for each net point, takes a union bound, and extends from the net to all discriminators by the parameter Lipschitz bound (Appendix B.1 of [[arora2017generalization]]).

## Remarks

- The source writes the number of samples as `m`, the measuring function as `\phi` with Lipschitz constant `L_{\phi}`, and the parameter-Lipschitz constant as `L`; this note writes $n$, $\psi$, $\kappa_\psi$, and $J$ to match the wiki notation.
- The bound is for the $\mathcal{F}$-divergence from fresh samples of both distributions; it is a uniform convergence statement over the discriminator class, not a statement about a generator trained against a discriminator.
