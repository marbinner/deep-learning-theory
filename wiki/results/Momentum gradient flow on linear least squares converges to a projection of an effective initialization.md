---
type: result
summary: On least squares linear regression, momentum gradient flow reaches the interpolator closest to an effective initialization shifted by the initial speed; zero initial speed restores gradient flow's solution.
rigor: proved
kind: proposition
provenance: published
source: "[[papazov2024leveraging]]"
locator: "Proposition 2"
assumes: ["[[Linear regression (definition)]]", "[[Momentum gradient flow]]", "[[More parameters than samples]]", "[[Infinite training time]]"]
independent-of: []
uses: ["[[Linear predictor]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Implicit bias of gradient descent]]", "[[Implicit bias of momentum]]"]
models: ["[[Linear regression]]"]
architectures: []
review: draft
---

Let the training data be $n$ samples $(x_i, y_i)$ with $x_i \in \mathbb{R}^d$ and $y_i \in \mathbb{R}$, in the overparameterized regime $d > n$, and let $\mathcal{S} = \{w^\star \in \mathbb{R}^d : x_i^\top w^\star = y_i \text{ for all } i\}$ be the affine set of interpolators of the [[Linear predictor|linear predictor]]. Run [[Momentum gradient flow|momentum gradient flow]] with parameter $\tau \ge 0$ on the [[Linear regression (definition)|least squares loss]] from $w_0$ with initial speed $\dot{w}_0$. As $t \to \infty$ the flow converges to

$$w^\infty = \arg\min_{w^\star \in \mathcal{S}} \lVert w^\star - (w_0 + \tau \dot{w}_0) \rVert_2 .$$

In particular, when the initial speed is zero, the limit is the element of $\mathcal{S}$ closest to $w_0$, the same solution as [[Gradient flow (definition)|gradient flow]], for every $\tau$. Only a non-zero initial speed moves the effective initialization by $\tau \dot{w}_0$ along the components orthogonal to the training inputs.

```quote
#### Proposition 2 ( Alvarez (2000) ) .

Initialised at $\theta_{0}$ with initial speed $\dot{\theta}_{0}$, momentum gradient flow

MGF

(
λ
)

over the least squares loss (3) converges towards

$\displaystyle\argmin_{\theta^{\star}\in\mathcal{S}}\|\theta^{\star}-(\theta_{0}+\lambda\dot{\theta}_{0})\|_{2}.$
```

> [!notation]
> - $\mathcal{S}$ — the affine set of coefficient vectors that fit all training examples exactly.
> - $\dot{w}_0$ — the initial time derivative of the weight vector.

## Proof

In [[papazov2024leveraging]], Proposition 2 is attributed to Alvarez (2000): the flow separates along the span of the inputs and its orthogonal complement, the orthogonal component obeys the damped linear equation with effective initial position $w_0 + \tau \dot{w}_0$, and the component in the span of the inputs is driven to fit the data.

## Remarks

- The source notes that with the usual initialization $\dot{w}_0 = 0$ "the presence of momentum has no effect on the recovered solution" ([[papazov2024leveraging]], Section 3). A non-zero initial speed, or a second initial iterate unequal to the first in a discrete run, is thus the only way momentum can change the selected interpolant in this linear least-squares setting.
- The result is for the continuous-time flow; it identifies a mechanism that can change the limit, the effective initialization, and does not by itself compare a discrete heavy-ball run at matched effective step size with gradient descent.
