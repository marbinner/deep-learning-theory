---
type: result
summary: On an objective whose curvature lies between an upper and a lower bound, gradient descent with a constant step size below two over the upper bound has an exact worst-case bound on the smallest gradient norm of its iterates.
rigor: proved
kind: theorem
provenance: published
source: "[[rotaru2024exact]]"
locator: "Theorem 2.4"
assumes: ["[[Bounded curvature of the training objective]]", "[[Constant step size below the stability threshold]]", "[[Objective bounded below by its smallest value]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Gradient descent (definition)]]"]
quantity: ["[[Gradient norm of the iterates]]"]
about: ["[[Gradient descent]]"]
review: draft
---

Let $\mathcal{L}$ be an objective on $\mathbb{R}^d$ whose curvature lies between two constants, an upper bound $U > 0$ and a lower bound $C < U$, and that is bounded below by $L_\star$. Run [[Gradient descent (definition)|gradient descent]]

$$\theta_i = \theta_{i-1} - \eta \, \nabla_\theta \mathcal{L}(\theta_{i-1}), \qquad i = 1, \dots, N,$$

from any $\theta_0$ with a constant learning rate $\eta$ such that $0 < \eta U < 2$, and let $N$ be the number of steps. Then

$$\frac{1}{2U} \min_{0 \le i \le N} \left\lVert \nabla_\theta \mathcal{L}(\theta_i) \right\rVert^2 \le \frac{\mathcal{L}(\theta_0) - L_\star}{1 + \eta U \, e},$$

where $e$ is a constant that the source gives in closed form as a function of $\eta U$, $\eta C$ and $N$ (its `p(l,u)` and `P_N`, Equation (6) of the source), and the bound is attained by a function in the class, so it is exact. Three cases of the lower bound give the bounds that are usually quoted:

- No lower bound at all, $C \to -\infty$: the bound becomes the standard rate $\bigl(1 + \sum_{i=0}^{N-1} \eta U (2 - \eta U)\bigr)^{-1}$, which uses only the upper bound and is generally not tight.
- Convex, $C = 0$: the bound is $\bigl(1 + \eta U \min\{2N, \, \frac{-1 + (1-\eta U)^{-2N}}{\eta U}\}\bigr)^{-1}$ (Theorem 2.2 of the source).
- Strongly convex, $C > 0$: the bound is $\bigl(1 + \eta U \min\{\frac{-1 + (1-\eta C)^{-2N}}{\eta C}, \, \frac{-1 + (1-\eta U)^{-2N}}{\eta U}\}\bigr)^{-1}$ (Theorem 2.3 of the source), and letting $C \to 0$ recovers the convex one.

```quote
Let $f\in\mathcal{F}_{\mu,L}$, with $\mu<0$, and consider $N$ iterations of (GD) with constant stepsizes $\gamma L\in(0,2)$ starting from $x_{0}$. Then the following bound holds: [...] Letting $\mu\searrow 0$, the rate for convex functions from Theorem 2.2 is recovered. [...] Theorem 2.4 recovers this result in the absence of lower curvature information, i.e., for $\mu\searrow-\infty$ and effectively becomes Theorem 2.5 covering the full stepsize domain $(0,2)$ [...] The proof of this celebrated result lacks the utilization of quadratic lower bounds and thus remains generally non-tight.
```

> [!notation]
> - $N$ — the number of steps of gradient descent.
> - $L_\star$ — the smallest value the objective takes, the gap being measured against it.
> - $e$ — the constant of the bound, a function of the step size, of the two curvature bounds and of the number of steps.

## Proof

In the source, Section 4 and its appendix. The proof goes through interpolation inequalities that connect iterates that are not consecutive, and tightness is shown by constructing a function in the class that attains the bound, in one to three dimensions.

## Remarks

- The source writes the objective `f`, the step size `γ`, the curvature bounds `μ` and `L`, the iterates `x_i`, the number of steps `N` and the constant of the bound `p`; the wiki writes $\mathcal{L}$, $\eta$, $\theta_i$ and $U$, $C$, $L_\star$, $N$, $e$ declared here. The wiki's $U$ and $C$ are the two bounds of [[Bounded curvature of the training objective]], which this result holds under, and its $L$ is the depth of a network.
- The source measures progress by the smallest gradient norm among the iterates rather than by the distance to a minimizer, which it says needs the minimizer to be known. It writes the numerator as the gap to the global minimum and notes that a bound with the observable gap $\mathcal{L}(\theta_0) - \mathcal{L}(\theta_N)$ differs only by a $+1$ in the denominator.
- The learning rate is bounded by the reciprocal of the upper curvature bound, $\eta U < 2$: this is the threshold of [[Constant step size below the stability threshold]], the range in which one step of the descent lemma lowers the objective. Above it this theorem has nothing to say, and the paper treats larger steps with a sequence of step sizes that is not constant (Theorem 2.18 of the source).
- The bound is a worst case over every objective with the two curvature bounds, and the worst-case functions are built to attain it. It says nothing about which objectives a trained network has, and a rate is not what one run does.