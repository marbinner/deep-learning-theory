---
type: result
summary: There is a one-dimensional online convex problem on which Adam has non-zero average regret, and so do any decay rates with the first below the square root of the second and any constant in the denominator under Kingma and Ba's conditions.
rigor: proved
kind: theorem
provenance: published
source: "[[reddi2018convergence]]"
locator: "Theorems 1, 2 and 6"
assumes: ["[[Adam]]", "[[Convex loss in the parameters]]"]
independent-of: [data, target, architecture, initialization, regime]
uses: ["[[Online convex optimization]]", "[[Regret of an online optimizer]]"]
about: ["[[Convergence of adaptive methods]]"]
review: draft
---

On an [[Online convex optimization]] problem whose losses are convex, [[Adam]] can fail to converge to the optimum: there is a sequence of one-dimensional linear losses on the feasible set $[-1, 1]$ for which the average [[Regret of an online optimizer|regret]] $\mathcal{R}_T / T$ does not tend to zero, and the iterate converges to the point of the feasible set with the largest regret, $+1$, while the best fixed point is $-1$. The construction takes the loss at step $t$ to be $Cx$ when $t \bmod 3 = 1$ and $-x$ otherwise, with $C > 2$, and runs Adam with the first-moment decay rate $\beta_1 = 0$ and the second-moment decay rate $\beta_2 = 1/(1 + C^2)$: the large gradient $C$ arrives once every three steps and is scaled down by the running second moment, so the two small opposite gradients push the iterate to the wrong end of the interval. The failure is not an artifact of that one setting:

- for any constant decay rates $\beta_1, \beta_2 \in [0, 1)$ with $\beta_1 < \sqrt{\beta_2}$ — the condition Kingma and Ba's analysis assumes, and one that is typically satisfied in the parameter settings used in practice — there is an online convex problem on which Adam has non-zero average regret (Theorem 2);
- for any constant $\xi > 0$ in the denominator of the update of Equation (3) of the source, which Kingma and Ba use in practice though not in their analysis, and for any hyperparameters satisfying all the conditions of Kingma and Ba's analysis, Adam with that update has non-zero average regret on an online convex problem with bounded gradients and a feasible set of bounded diameter (Theorem 6);
- the same holds in the stochastic convex setting: for any such decay rates there is a stochastic convex problem on which Adam does not converge to the optimal solution (Theorem 3, stated separately below).

```quote
Theorem 1. There is an online convex optimization problem where Adam has non-zero average regret i.e., $R_{T}/T\nrightarrow 0$ as $T\rightarrow\infty$.
```

```figure
id: adam-average-regret-floor
title: The regret the counterexample makes Adam pay, per step, against the slope *C* of the large-gradient loss
about: The regret the proof of Theorem 1 of Reddi, Kale and Kumar, "On the Convergence of Adam and Beyond", arXiv:1904.09237, derives for its own construction on the interval [-1, 1]: on the losses `Cx` where t mod 3 = 1 and `-x` elsewhere, with the decay rates of that theorem, every block of three steps costs at least 2C − 4, so the regret after T steps is at least (2C − 4)T/3 and the average regret lies at or above (2C − 4)/3. The curve is that floor on the average regret, a straight line in C, for C from 2 to 20; it is a bound on the average regret and not a measured run. The proof of Theorem 1 takes C greater than or equal to 2, where its bound is 0 at C = 2, while Section 3 states the construction for C greater than 2. The vertical rule stands at the slope the control sets.
x: slope *C* of the large-gradient loss | 2 .. 20
y: average regret over the best fixed point, at or above the floor | 0 .. 12
control: c | slope *C* at the vertical rule | 2 .. 20 step 0.5 | 5
series: floor on the average regret | (2*x - 4) / 3
rule: x = c | the slope the control sets
```

> [!notation]
> - $T$ — the number of steps of the run.
> - $C$ — the slope of the loss on the steps where $t \bmod 3 = 1$ in the counterexample, larger than two.
> - $\alpha$ — the constant of the step size $\alpha/\sqrt{t}$.

## Proof

The source proves Theorem 1 in its Appendix A by induction: with the stated decay rates and a step size $\alpha_t = \alpha/\sqrt{t}$ with $\alpha < \sqrt{1 - \beta_2}$, the iterate returns to $+1$ every three steps and stays positive in between, so every block of three steps contributes regret at least $2C - 4$. Theorem 2 assumes $\beta_1 < \sqrt{\beta_2}$ and uses the construction of Appendix B with a slope $C$ chosen, depending on $\beta_1$ and $\beta_2$, among the even integers that satisfy the three conditions of Equation (7) of that appendix, which hold for a large enough $C$; the loss is then $Cx$ once every $C$ steps and $-x$ otherwise, and the regret is at least $2$ per block of $C$ steps, so $R_T \ge 2(T - T_1')/C$. Theorem 6 covers any constant $\xi > 0$ in the denominator of the update of Equation (3), for a setting whose hyperparameters satisfy all the conditions of Kingma and Ba's analysis: it proves the case $\xi = 1$, where the second-moment decay rate is $\beta_2 = 2/[(1 + C^2) C^2]$ in place of the $1/(1 + C^2)$ of Theorem 1, with the slopes $C \ge 2$ and $-1$, and then gets the general case by rescaling the sequence of functions by $\sqrt{\xi}$, so that the functions have slopes $C\sqrt{\xi}$ and $-\sqrt{\xi}$ and the regret is at least $(2C - 4)\sqrt{\xi}$ per three steps; the decay rate stated for that theorem is left as it is.

## Remarks

- The counterexample is online: the losses are revealed one at a time and may be chosen adversarially. The stochastic version, Theorem 3 below, shows the failure survives when the losses are draws from a fixed distribution.
- The result says the average regret does not vanish; it does not say the iterates diverge. In the constructed problem they converge — to the worst point of the feasible set.
- Classic stochastic gradient descent and AdaGrad do not suffer from this problem: their per-coordinate learning rates never increase — the source writes that the change of the inverse learning rate stays positive semi-definite at every step, which follows from their update rules; AMSGrad restores that property with its maximum second-moment estimate, as [[AMSGrad converges on online convex problems]] shows.
- The source notes that the examples hold for a constant step size as well, and that while the sequence is constructed, scenarios in which rare large gradients are followed by small opposite ones can at the very least slow convergence.
- The decay rates in the theorems are constant; the source states that its analysis extends to a decreasing first-moment rate because the critical parameter is the second one, bounded away from one, and that Kingma and Ba's analysis relies on a decreasing first-moment rate.