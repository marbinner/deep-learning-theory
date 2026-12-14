---
type: result
summary: "Along every trajectory of the self-attention flow of tokens on the sphere the interaction energy does not decrease, whatever the initial configuration and the number of tokens."
rigor: proved
kind: proposition
provenance: published
source: "[[geshkovski2025mathematical]]"
locator: "Eq. (3.6)"
assumes: ["[[Self-attention flow of tokens on the sphere]]"]
uses: ["[[Interaction energy of a token configuration]]"]
quantity: ["[[Interaction energy of a token configuration]]"]
about: ["[[Token dynamics as interacting particles]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Along every trajectory of the [[self-attention flow of tokens on the sphere]], the [[interaction energy of a token configuration]] does not decrease. For every $\beta > 0$, every $d \ge 2$, every $N$ and every initial configuration,

$$\frac{\mathrm{d}}{\mathrm{d}t} \mathsf{E}_{\beta}[\mu(t)] \ge 0 \qquad \text{for all } t \ge 0,$$

where $\mu(t)$ is the empirical measure of the tokens at time $t$. The derivative is the integral of the squared norm of the velocity field, weighted by the partition function: it is zero exactly where the velocity field vanishes.

```quote
Recalling the definition of $Z_{\beta,\mu}(x)$ in (3.3), we see that $e^{-\beta}\leq Z_{\beta,\mu}(x)\leq e^{\beta}$ for all $x\in\mathbb{S}^{d-1}$. The identity (3.6) therefore indicates that $\mathsf{E}_{\beta}$ increases along trajectories of (3.4). (Similarly, should $V=-I_{d}$, the energy $\mathsf{E}_{\beta}$ would decrease along trajectories.)
```

## Proof

In the source, by integration by parts on the sphere: the derivative of $\mathsf{E}_{\beta}$ along the flow is the integral of the squared norm of the velocity field weighted by $Z_{\beta,\mu}$, which is non-negative. The source states the computation as Eq. (3.6) and draws the conclusion in the paragraph after it. The same computation for the unnormalized flow is Lemma 3.7 of the source.

## Remarks

- The statement is an identity about the derivative, and the monotonicity is its sign. It says nothing about convergence: a non-decreasing energy that is bounded above need not have the tokens converge, and the source proves convergence separately.
- The source calls the case of the identity value matrix attractive and the case of its negative repulsive: with the value matrix negated the same computation gives the opposite sign. The flow defined here is the attractive case.
