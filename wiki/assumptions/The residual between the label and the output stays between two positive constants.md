---
type: assumption
summary: The absolute difference between the label and the network output stays above one positive constant and below another on the whole perturbation ball.
axis: target
source: "[[deng2020understanding]]"
locator: "Settings 3"
review: draft
---

There are positive constants $\ell_{\mathrm{low}}$ and $u_{\mathrm{high}}$ with $\ell_{\mathrm{low}} < |y - f(x + \delta)| < u_{\mathrm{high}}$ for every perturbation $\delta$ in the ball of radius $\varepsilon$ around the input: the network output stays a positive distance away from the label over the whole ball, and not arbitrarily far from it either.

> [!notation]
> - $\delta$ — the perturbation added to the input $x$ to make the adversarial example.
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.
> - $\ell_{\mathrm{low}}$ — the lower constant of this condition: the absolute residual between the label and the network output stays above it on the whole ball.
> - $u_{\mathrm{high}}$ — the upper constant of this condition: the absolute residual stays below it on the whole ball.

```quote
In this paper, we always consider the problem under the following settings unless we state explicitly otherwise. [...] There exist ${\mathcal{L}},{\mathcal{U}}>0$ such that ${\mathcal{L}}<|y-f({\bm{a}},{\bm{W}},{\bm{\delta}}+\bm{{\bm{x}}})|<{\mathcal{U}}$ for all ${\bm{\delta}}\in{\mathbb{B}}(\bm{0},\varepsilon)$.
```

## Remarks

- The source motivates it from the initial phase of training: the parameters are at their random initialization, so the output is far from the label, the absolute residual is lower bounded by a positive constant, and by continuity the residual stays bounded away from zero over a small ball (Section 5.2 of the source).
- The lower constant enters the proof: the progress of each step of the ascent is bounded below in terms of it (Lemma 4.3 of the source), and the sets of points near local maxima and minima are defined through it (Lemma 4.5 of the source).
- For the squared-error loss of equation (2) of the source the residual is $|y - f|$ itself; the source's extension to general losses (Section 5.2) replaces it with two conditions — the derivative of the loss with respect to the output stays between two positive constants and its second derivative is bounded by a constant — and says that under them all of its conclusions stand without changing the scale of $\varepsilon$ and $\eta$; these are conditions on the objective rather than on the target.