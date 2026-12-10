---
type: result
summary: On the phase retrieval problem with Gaussian inputs, heavy ball momentum enters a strongly convex neighbourhood of the solution faster than gradient descent, by a factor that grows with the momentum parameter.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2021quickly]]"
locator: "Theorem 1"
assumes: ["[[Gaussian design for phase retrieval]]", "[[Heavy Ball update]]", "[[Small constant learning rate]]", "[[Sample size above the dimension in phase retrieval]]"]
independent-of: [target, architecture]
about: ["[[Momentum]]"]
review: draft
---

Let the training inputs $x_i$ be [[Gaussian design for phase retrieval|Gaussian]], the labels $y_i = (x_i^\top \theta_\star)^2$, and the objective the phase retrieval loss $\mathcal{L}(\theta) = \frac{1}{4n}\sum_{i=1}^n\bigl((x_i^\top \theta)^2 - y_i\bigr)^2$. Run the [[Heavy Ball update|heavy ball update]] with step size $\eta$ and momentum parameter $\beta \in [0, 1]$, from an initial point $\theta_0$ whose projection on $\theta_\star$ satisfies $|\theta_0^\parallel| \gtrsim 1/\sqrt{d \log d}$ and with $\lVert \theta_0 \rVert < 1/3$, and suppose the approximated dynamics hold with the perturbations bounded by $c_n \le \zeta$ and the momentum bounded by $c_m$. The benign region is strongly convex because the number of samples is large, $n \gtrsim d \log d$, as the source assumes. If

$$\eta \le \frac{1}{36(1+\zeta)\max\{c_m, 1\}},$$

then heavy ball enters the benign region $\mathbb{B}_\zeta(\theta_\star)$ or $\mathbb{B}_\zeta(-\theta_\star)$ in at most

$$T_\zeta \lesssim \frac{\log d}{\eta\bigl(1 + q_\eta \beta\bigr)}$$

iterations, where $q_\eta = 1/(1+\eta/2) \le 1$, and after entering, the distance to $\theta_\star$ or $-\theta_\star$ shrinks linearly. The number of iterations gradient descent needs to enter the same region is reduced by the factor $1 + q_\eta \beta$: the larger the momentum parameter, the faster heavy ball enters, and the smaller the step size, the larger that factor.

```quote
Assume that the initial point $w_{0}$ satisfies $|w_{0}^{\parallel}|\gtrsim\frac{1}{\sqrt{d\log d}}$ and $\|w_{0}\|<\frac{1}{3}$. [...] If the step size $\eta$ satisfies $\eta\leq\frac{1}{36\big(1+\zeta\big)\max\{c_{m},1\}}$, then Heavy Ball (Algorithm 1 & 2) takes at most [...] number of iterations to enter the benign region [...] where $c_{\eta}:=\frac{1}{1+\eta/2}\leq 1$. Furthermore, for all $t\geq T_{\zeta}$, the distance is shrinking linearly for some values of $\eta$ and $\beta<1$.
```

> [!notation]
> - $\theta_\star$ — the signal to recover, a unit vector; only its sign is unrecoverable. The source writes `w_\star`.
> - $\theta_0^\parallel$ — the projection of the initial point on $\theta_\star$.
> - $\zeta$ — the radius of the benign region, a positive number.
> - $c$ — a bound the source writes with a subscript: `c_n` bounds the perturbations of the approximated dynamics and is at most $\zeta$, and `c_m` bounds the norm of the momentum for all $t \le T_\zeta$.
> - $q_\eta$ — the constant $1/(1+\eta/2)$, at most $1$.
> - $T_\zeta$ — the first step at which the iterate is in the benign region.
> - $\mathbb{B}_\zeta(\theta_\star)$ — the ball of radius $\zeta$ around $\theta_\star$.

## Proof

The source proves it in Section 3.2 and Appendix D, by splitting the iterations into a stage in which the signal component grows and a stage in which the iterate is in the benign region, and by bounding the growth of the signal component with a scalar recursion (Lemma 1) that momentum accelerates.

## Remarks

- The source carries an erratum: the proof of Theorem 1 has a bug that the authors were working on at the time of the latest version (the erratum is in the abstract of [[wang2021quickly]]). The statement above is as the paper states it; the source's own erratum says the proof of Theorem 1 has a bug the authors are working on, so the statement, though stated in the paper, rests on a proof the authors flag as flawed.
- The result is for the deterministic heavy ball update on one non-convex problem, not for stochastic gradient descent with momentum on a network. The second stage, linear convergence inside the benign region, rests on existing local strong convexity rather than new analysis.
- The bound counts iterations to enter the benign region, not to reach the solution; after entering, the rate is linear but its constant depends on the smoothness and strong convexity of the objective in that region.
- The condition on the approximated dynamics and the bounded momentum are technical; the source notes the initial-point condition can be met by a Gaussian or uniform-on-a-sphere initialization.