---
type: result
aliases: ["The adaptive update of the slingshot example converges on a diagonal quadratic exactly up to curvature two constants over the step size and stays bounded above it"]
summary: "On a quadratic with a diagonal Hessian, the update that divides each gradient coordinate by its absolute value plus ξ converges from every start along a coordinate of curvature at most 2ξ/η, and above that stays bounded and oscillates."
rigor: proved
kind: theorem
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
assumes: ["[[A strongly convex quadratic objective]]", "[[Each coordinate steps by its gradient over the gradient's absolute value plus a constant]]"]
independent-of: [data, target, architecture, initialization, regime]
supports: ["[[The adaptive denominator makes the last-layer norm growth stall at high curvature]]"]
about: ["[[Slingshot mechanism]]"]
review: draft
---

Let the training objective be the [[A strongly convex quadratic objective|strongly convex quadratic]] $\mathcal{L}(\theta) = \tfrac12 \theta^\top A \theta + v^\top \theta + c$ on $\mathbb{R}^p$, with a diagonal Hessian $A = \operatorname{diag}(a_1, \dots, a_p)$, every $a_j > 0$, and minimizer $\theta^\star = -A^{-1} v$. Train it with [[Each coordinate steps by its gradient over the gradient's absolute value plus a constant|the update that divides each coordinate of the gradient by its absolute value plus a constant]] $\xi > 0$, with step size $\eta > 0$, and write $e_t = \theta_t - \theta^\star$. Each coordinate of the error then evolves on its own. For a coordinate $j$ with curvature $a = a_j$:

1. If $a \le 2\xi/\eta$, then $e_{t,j} \to 0$ from every start, and $|e_{t,j}|$ decreases at every step until it is zero.
2. If $a > 2\xi/\eta$, write $r = \eta - \xi/a$ and $\delta = \eta/2 - \xi/a$, so that $0 < \delta < r$. Then:
   - the minimizer repels: $e_{t,j} \to 0$ only from the at most countably many starts from which $e_{t,j}$ becomes exactly zero after finitely many steps;
   - from every start, $|e_{t,j}| < r$ after at most $\lfloor |e_{0,j}| / r \rfloor$ steps, and at every step after;
   - the points $\pm\delta$ form an orbit of period two: from $e_{t,j} = \pm\delta$ the next error is $\mp\delta$. Its multiplier is $(1 - 4\xi/(\eta a))^2 < 1$, so it attracts every start close enough to it.

So at every curvature, $|e_{t,j}| \le \max(|e_{0,j}|, \eta)$ for all $t$. [[Gradient descent (definition)|Gradient descent]] with the same step size diverges on the coordinate once $a > 2/\eta$. The curvature beyond which this update can no longer reach the minimizer is $2\xi/\eta$, and beyond it the run oscillates in a band narrower than $\eta$.

```figure
id: adaptive-update-quadratic-orbit
title: Where the adaptive update of the slingshot example settles on a quadratic, against the curvature *a*
about: The theorem of this note, for the update that divides the gradient by its absolute value plus ξ, with step size η, on a quadratic of curvature a. The error goes to zero when a ≤ 2ξ/η. Above that it ends in the band |e| < η − ξ/a, which holds an attracting orbit of period two at ±(η/2 − ξ/a). The coloured curve is the amplitude of that orbit, zero below the threshold; the grey curve is the edge of the band; the vertical line is the threshold 2ξ/η. Drawn for a from 10⁻⁴ to 10⁴ on a logarithmic axis, for the η and ξ that the controls set. These are the formulas of the theorem, not a simulation.
x: curvature *a* | 0.0001 .. 10000 | log
y: distance from the minimizer | 0 .. 0.12
control: lr | step size *η* | 0.01 .. 0.2 step 0.01 | 0.1
control: lxi | constant, log₁₀ *ξ* | -8, -6, -4, -3, -2 | -3
let: xi = 10^lxi
series: amplitude of the orbit, *η*/2 − *ξ*/*a* | if(x > 2*xi/lr, lr/2 - xi/x, 0)
series: edge of the band, *η* − *ξ*/*a* | if(x > 2*xi/lr, lr - xi/x, nan) | grey
rule: x = 2*xi/lr | 2*ξ*/*η*
```

> [!notation]
> - $A$ — the Hessian of the quadratic objective, here diagonal; $a_j$ is its $j$-th diagonal entry, the curvature along coordinate $j$.
> - $a$ — the curvature $a_j$ of the coordinate at hand.
> - $v$ — the vector of the linear term of the quadratic objective.
> - $c$ — the constant term of the quadratic objective.
> - $\theta^\star$ — the minimizer of the quadratic objective.
> - $e_t$ — the error $\theta_t - \theta^\star$ at step $t$; $e_{t,j}$ is its coordinate $j$.
> - $\xi$ — the constant added to the absolute value of each coordinate of the gradient in the denominator of the update.
> - $r$ — the half-width $\eta - \xi/a$ of the band that the error of a coordinate enters above the threshold.
> - $\delta$ — the amplitude $\eta/2 - \xi/a$ of the orbit of period two.
> - $F$ — the map that takes the error of one coordinate to its error one step later.
> - $s$ — the length $s(u)$ of the step taken from an error of size $u$.
> - $u$ — the size $|e|$ of the error of one coordinate.
> - $q$ — a function of $u$ used in the proof that the band is mapped into itself.

## Proof

The gradient is $\nabla \mathcal{L}(\theta_t) = A\theta_t + v = A e_t$, whose coordinate $j$ is $a_j e_{t,j}$. Since the update acts on each coordinate alone, $e_{t+1,j} = F(e_{t,j})$ with

$$F(e) = e - \eta\, \frac{a e}{a|e| + \xi} = e\, \frac{a|e| + \xi - \eta a}{a|e| + \xi} ,$$

where $a = a_j$. The map $F$ is odd and continuous, and $F(0) = 0$. For $u \ge 0$ write $s(u) = \eta a u / (a u + \xi)$, the length of the step taken from an error of size $u$; $s$ is increasing, with $0 \le s(u) < \eta$.

*Part 1.* Let $a \le 2\xi/\eta$ and $e \ne 0$. Then $-(a|e| + \xi) < a|e| + \xi - \eta a < a|e| + \xi$: the right inequality because $\eta a > 0$, the left because $\eta a \le 2\xi < 2(a|e| + \xi)$. Hence $|F(e)| < |e|$. The sizes $|e_{t,j}|$ therefore decrease until one is zero, after which they stay zero. If none is zero, they decrease to a limit $u \ge 0$. By continuity $|F(u)| = u$, which the strict inequality forbids unless $u = 0$.

*Part 2.* Let $a > 2\xi/\eta$; then $\eta a > 2\xi$, so $r > \delta > 0$.

*The minimizer repels.* For $0 < |e| < \delta$ we have $a|e| + \xi < \eta a / 2$, so $(\eta a - a|e| - \xi)/(a|e| + \xi) > 1$ and $|F(e)| > |e|$. Suppose $e_{t,j} \to 0$ and no $e_{t,j}$ is zero. Then from some step on $0 < |e_{t,j}| < \delta$, and the sizes increase strictly from there on, which contradicts their tending to zero. So the error tends to zero only if it is zero after finitely many steps. The equation $F(e) = y$ has at most two solutions with $e > 0$, since there it reads $e(ae + \xi - \eta a) = y(ae + \xi)$, a quadratic in $e$. Likewise it has at most two with $e < 0$, and $e = 0$ solves it only for $y = 0$. Every point therefore has finitely many preimages under $F$, and the starts that reach zero, the union over $k$ of the preimages of $0$ under $F^k$, are countably many.

*Entering the band.* If $|e| \ge r$, then $s(|e|) \ge s(r) = r$, because $a r + \xi = \eta a$, and $s(|e|) \le |e|$, because $a|e| + \xi \ge \eta a$. So $F(e)$ is zero or has the sign of $e$, and $0 \le |F(e)| = |e| - s(|e|) \le |e| - r$. Starting from $|e_{0,j}|$, the size thus falls by at least $r$ at each step while it is at least $r$, so it is below $r$ after at most $\lfloor |e_{0,j}|/r \rfloor$ steps.

*Staying in the band.* Let $0 < u = |e| < r$. Then $a u + \xi < \eta a$, so $s(u) > u$, and $|F(e)| = s(u) - u$. Now $s(u) = \eta - \eta\xi/(a u + \xi)$, so $|F(e)| < r$ is equivalent to $q(u) > \xi/a$, where $q(u) = \eta\xi/(a u + \xi) + u$. On $u \ge 0$ the function $q$ is convex, and it is smallest where $a u + \xi = \sqrt{\eta \xi a}$; that point has $u \ge 0$ because $\eta a > \xi$. Its smallest value is $2\sqrt{\eta\xi/a} - \xi/a$. This exceeds $\xi/a$ exactly when $\sqrt{\eta\xi/a} > \xi/a$, that is when $\eta a > \xi$, which holds. With $F(0) = 0$, the band $|e| < r$ is mapped into itself.

*The orbit of period two.* At $u = \delta$, $a\delta + \xi = \eta a/2$, so $s(\delta) = 2\delta$ and $F(\delta) = \delta - 2\delta = -\delta$; by oddness $F(-\delta) = \delta$. Away from zero $F$ is differentiable, with $F'(e) = 1 - \eta a \xi / (a|e| + \xi)^2$, an even function of $e$. The multiplier of the orbit is $(F \circ F)'(\delta) = F'(-\delta)\,F'(\delta) = F'(\delta)^2$, and $F'(\delta) = 1 - \eta a\xi/(\eta a/2)^2 = 1 - 4\xi/(\eta a)$. Since $0 < 4\xi/(\eta a) < 2$, this lies in $(-1, 1)$. So $\delta$ is a fixed point of the continuously differentiable map $F \circ F$ with derivative of modulus below one, and it attracts every start in some interval around it. The same holds for $-\delta$.

*The bound.* In part 1 the size never grows. In part 2 it falls while it is at least $r$, and stays below $r < \eta$ once it is below $r$. So $|e_{t,j}| \le \max(|e_{0,j}|, \eta)$.

*Gradient descent.* With the same step size, gradient descent gives $e_{t+1,j} = (1 - \eta a) e_{t,j}$, which grows without bound from every $e_{0,j} \ne 0$ when $a > 2/\eta$. $\square$

## Remarks

- For a general symmetric positive definite $A$, the source shows that $\lVert A \rVert < 2\xi/\eta$ in the spectral norm is enough for convergence (Section 3.1, quoted in [[The adaptive denominator makes the last-layer norm growth stall at high curvature]]). For a diagonal $A$, the theorem shows that the condition is also necessary, coordinate by coordinate, and what happens beyond it: no divergence, but an oscillation whose amplitude $\eta/2 - \xi/a$ grows towards $\eta/2$ with the curvature.
- What it settles of the conjecture is its second part, in this example: the constant $\xi$ fixes the curvature that a run tolerates, $2\xi/\eta$. A smaller $\xi$ tolerates less, as the source predicts. Of the first part, that the weights are flung elsewhere once the curvature is too high, it shows that a fixed quadratic does not do it: above the threshold the error stays in a band narrower than the step size. A fling would have to come from what the quadratic lacks, such as a curvature that changes along the path.
- For a Hessian that is not diagonal, the coordinates are coupled through $|A e_t|$. There, [[The slingshot example's adaptive update converges on every positive definite quadratic with top curvature at most two constants over the step size]] gives three things: convergence from every start when the top eigenvalue is at most $2\xi/\eta$, an unstable minimizer above that, and a bounded loss at every curvature. Neither theorem covers the momentum and the averaged squared gradient of [[Adam]] with nonzero decay rates. Nor does it say whether every start in the band ends on the orbit of period two. Near both ends of the range above the threshold, as $a$ falls to $2\xi/\eta$ and as $a$ grows without bound, the multiplier tends to one, and the orbit attracts slowly there.
