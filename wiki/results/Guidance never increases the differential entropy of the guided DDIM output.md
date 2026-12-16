---
type: result
summary: For a Gaussian mixture with one shared covariance and exact guidance, the differential entropy of the guided continuous-time DDIM output is at most that of the unguided output whenever the initial entropies are ordered.
rigor: proved
kind: theorem
provenance: published
source: "[[wu2024theoretical]]"
locator: "Theorem 4.2"
assumes: ["[[Gaussian mixture with one shared covariance]]", "[[Positive mixture weights for every class]]", "[[Ornstein-Uhlenbeck Gaussian forward process]]", "[[Classifier-free guidance of a diffusion flow with exact scores]]", "[[Entropy ordering of the guided and unguided initializations]]"]
independent-of: [target, objective, regime]
architectures: ["[[Diffusion models]]"]
about: ["[[Effect of guidance on diversity]]"]
review: draft
---

Under [[Gaussian mixture with one shared covariance|a Gaussian mixture with one shared covariance]] whose component weights are all positive, with [[Ornstein-Uhlenbeck Gaussian forward process|an Ornstein–Uhlenbeck forward process]], [[Classifier-free guidance of a diffusion flow with exact scores|exact-score guidance]], and a non-degenerate covariance $\Sigma$, let $h(\tau)$ and $h_0(\tau)$ be the differential entropies of the guided and unguided continuous-time DDIM states at diffusion time $\tau$. Under [[Entropy ordering of the guided and unguided initializations|the ordered initial entropies]] $h_0(0)\ge h(0)$, for every $\tau\ge 0$ the guided process has no larger differential entropy:

$$h_0(\tau)\ge h(\tau).$$

In particular, at the final time the guided output distribution has lower differential entropy than the unguided one.

```quote
We assume that both $x_{0}$ and $z_{0}$ have probability density functions with respect to the Lebesgue measure, and the corresponding differential entropies exist and are finite, satisfying $H_{0}(0)\geq H(0)$.
We also assume model (1.1), $\Sigma$ is non-degenerate, as well as the second point of Assumption 3.1.
Then for all $0\leq t\leq T$, it holds that $H_{0}(t)\geq H(t)$.
```

> [!notation]
> - $h$ — the differential entropy of the guided DDIM state at diffusion time $\tau$; $h_0$ is that of the unguided state. The source writes `$H(t)$` and `$H_0(t)$`.
> - $\tau$ — the diffusion time of the forward and reverse processes. The source writes `$t$`.

## Proof

The source proves Theorem 4.2 in Appendix B.3 using the Fokker–Planck equation for the DDIM density. The theorem does not require the mean directions of Assumption 3.1 to be nearly orthogonal, only its second item on positive weights and a non-degenerate covariance.

## Remarks

The result bounds the overall differential entropy, not the probability mass of one component among several inside the conditioning class. In the source's Gaussian mixture model each class label indexes one component of a shared-covariance mixture, so the theorem does not compare modes of different widths. The source also proves a discretized DDIM analogue under step-size conditions (Theorem 5.2) and a classification-confidence comparison (Theorems 3.3 and 3.6).

