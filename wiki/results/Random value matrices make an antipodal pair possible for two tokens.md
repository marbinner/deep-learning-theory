---
type: result
summary: "For two tokens with random value matrices and orthonormal query-key product, an antipodal pair has positive probability exactly when d minus 2 is below cosh(2 beta)."
rigor: proved
kind: theorem
provenance: published
source: "[[fedorov2026clustering]]"
locator: "Theorem 2"
assumes: ["[[Diffusion-scaled residual token update with RMS normalization]]", "[[Independent bounded value matrices]]", "[[Orthonormal query-key product]]", "[[Two tokens]]", "[[Initial token positions are distinct and not antipodal]]"]
independent-of: [target, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Token dynamics as interacting particles]]"]
review: draft
---

Let $N = 2$, let the initial token positions have inner product $Z_0 \in (-1,1)$ ([[Initial token positions are distinct and not antipodal]]), and let the tokens evolve under the [[Diffusion-scaled residual token update with RMS normalization|diffusion-scaled residual token update with RMS normalization]] with [[Independent bounded value matrices|independent bounded value matrices]] and the [[Orthonormal query-key product|orthonormal query-key product]]. Let $Y^1_t, Y^2_t$ be the continuous-time diffusion on the sphere obtained as the depth tends to infinity (Theorem 1, Eq. (6) of the source), and define the events

$$A_1 = \left\{ \lVert Y^1_t - Y^2_t \rVert \to 0 \right\}, \qquad A_2 = \left\{ \lVert Y^1_t + Y^2_t \rVert \to 0 \right\}.$$

Then $\mathbb{P}(A_1) + \mathbb{P}(A_2) = 1$ and $\mathbb{P}(A_1) > 0$, and moreover:

- if $d - 2 \ge \cosh(2\beta)$, then $\mathbb{P}(A_2) = 0$;
- if $d - 2 < \cosh(2\beta)$, then $\mathbb{P}(A_2) > 0$.

Thus randomness in the value matrices creates a positive-probability regime where the two tokens collapse to antipodal points instead of a single cluster, which cannot happen in the deterministic attention flow with $Q = C = I_d$.

> [!notation]
> - $Y^i_t$ — the vector of token $i$ at time $t$ in the continuous-time diffusion limit.
> - $A_1$ — the event that the two tokens converge to one point.
> - $A_2$ — the event that the two tokens converge to an antipodal pair.
> - $\mathsf{A}_{\beta}^{\mathrm{U}}$ — the unnormalized attention map of the scalar-noise hybrid model mentioned in the remarks.
> - $\varepsilon$ — the noise amplitude of the scalar-noise hybrid model mentioned in the remarks.

```quote
#### Theorem 2 .

Let $N=2$ and let the tokens follow (6).
Suppose that Assumption 2 holds. Then, $\mathbb{P}(A_{1})+\mathbb{P}(A_{2})=1$. Moreover, $\mathbb{P}(A_{1})>0$ and furthermore:

- •

$d-2\geq\cosh(2\beta)$ implies $\mathbb{P}(A_{2})=0$,

- •

$d-2<\cosh(2\beta)$ implies $\mathbb{P}(A_{2})>0$.
```

## Remarks

- The result is a two-token phase transition in the limiting diffusion, whose noise comes from the independent random value matrices; the source states that in the deterministic setting with $Q = C = I_d$ the tokens always converge to a single cluster for every $\beta$ and $d$ ([[fedorov2026clustering]]).
- For the two-token unnormalized scalar-noise hybrid model ($N=2$, $\mathsf{A}_{\beta}=\mathsf{A}^{\mathrm{U}}_{\beta}$, Assumption 2 that $Q^\top C=I_d$, limiting SDE (8)), the source also proves that noise amplitude $\varepsilon$ separates guaranteed single-cluster convergence for $\varepsilon^2 < 2\exp(-\beta)$ from guaranteed antipodal convergence for $\varepsilon^2 > 2\exp(-\beta)$ (Proposition 1).
- The result is about the long-time limit and does not characterize the time to reach either outcome; the proof takes a non-random initial inner product $Z_0 \in (-1,1)$ and says the same conclusions hold for random initial distributions by convolution, and the source reports numerically that antipodal structures persist for more than two tokens and leaves their stability open ([[fedorov2026clustering]]).
