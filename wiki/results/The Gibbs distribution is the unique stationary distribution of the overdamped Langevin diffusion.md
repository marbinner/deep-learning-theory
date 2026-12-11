---
type: result
summary: For an objective with a Lipschitz gradient and a normalizable Gibbs distribution, the overdamped Langevin diffusion has the Gibbs distribution as its unique stationary distribution.
rigor: proved
kind: theorem
provenance: published
source: "[[durmus2016nonasymptotic]]"
locator: "Section 2, under L 1"
assumes: ["[[Lipschitz gradient of the training objective]]", "[[Overdamped Langevin diffusion]]"]
uses: ["[[Gibbs distribution]]"]
independent-of: [data, target, architecture, initialization, regime]
about: ["[[Langevin dynamics]]"]
review: draft
---

Let the training objective $\mathcal{L}$ have a [[Lipschitz gradient of the training objective|Lipschitz gradient]] and let its [[Gibbs distribution]] $\mu_\beta$ at inverse temperature $\beta>0$ be normalizable. Then the [[Overdamped Langevin diffusion|overdamped Langevin diffusion]] has $\mu_\beta$ as its unique stationary distribution: if $\theta_0$ is drawn from $\mu_\beta$, then $\theta_t$ is distributed as $\mu_\beta$ for every $t \ge 0$, and no other probability distribution has this property.

```quote
Under L 1, by [20, Theorem 2.4-3.1] for every initial point $x\in\mathbb{R}^{d}$, there exists a unique strong solution $(Y_{t}(x))_{t\geq 0}$ to the Langevin SDE (1). Define for all $t\geq 0$, $x\in\mathbb{R}^{d}$ and $\mathrm{A}\in\mathcal{B}(\mathbb{R}^{d})$, $P_{t}(x,\mathrm{A})=\mathbb{P}\left(Y_{t}(x)\in\mathrm{A}\right)$. The semigroup $(P_{t})_{t\geq 0}$ is reversible w.r.t. $\pi$, and hence admits $\pi$ as its (unique) invariant distribution.
```

## Proof

Reversibility with respect to $\mu_\beta$ makes $\mu_\beta$ invariant: the transition kernel is self-adjoint on $L^2(\mu_\beta)$, so the expectation of every bounded measurable function is unchanged by the dynamics. For uniqueness, the noise is nondegenerate and the density is positive everywhere, so the diffusion is irreducible and has at most one invariant probability measure; the source states the uniqueness in the same passage (Section 2).

## Remarks

- The source writes the potential as `U`, the state as `x` and the target density as `π`; they are $\mathcal{L}$, $\theta$ and $\mu_\beta$ here.
- The source's equation (1) has inverse temperature one, with the temperature folded into the potential. The equation above carries it explicitly: replacing $\mathcal{L}$ by $\beta\mathcal{L}$ and the time $t$ by $t/\beta$ in the source's equation gives the same process, and its stationary density is $\exp(-\beta\mathcal{L})$.
- The statement is about the stationary distribution. It says that the distribution of the diffusion at a large time is close to the Gibbs distribution only when the diffusion mixes; the rate of mixing is a separate question, which the source treats under stronger conditions (Section 1).
- The statement assumes that the Gibbs distribution is normalizable, as the source's setup does; a loss that grows without bound at infinity is one condition under which this holds.
