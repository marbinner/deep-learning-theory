---
type: assumption
summary: The start of the projected gradient ascent on the inner maximization is drawn from the uniform distribution on the perturbation ball.
axis: initialization
source: "[[deng2020understanding]]"
locator: "Settings 4"
review: draft
---

The start $\delta_0$ of the [[Projected gradient descent adversary|projected gradient ascent]] on the inner maximization is drawn from the uniform distribution on the interior of the ball of radius $\varepsilon$ around the input; the source states no result for another start.

> [!notation]
> - $\delta_0$ — the perturbation at which the ascent starts: the point of the ball the first step of the ascent moves from.
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.

```quote
${\bm{\delta}}_{0}$ is initialized by drawing from a uniform distribution over ${\mathbb{B}}^{\circ}(\bm{0},\varepsilon)$, where ${\mathbb{B}}^{\circ}$ stands for the interior of the ball ${\mathbb{B}}$.
```

## Remarks

- The source states this as one of the settings of its theorems (Settings 4) and repeats it where the ascent is defined: the start is uniformly sampled in the ball.
- The uniform start is what the source's Lemma 4.5 works with: under its conditions — a learning rate below the source's $\eta<\min\{1,\,\mathcal{L}B_l\}$, where the source's $\mathcal{L}$ is its lower residual constant and $B_l$ the lower bound of Lemma A.1, and the angle condition of its equation (6) for all pairs of points on the sphere, which the source says holds for small enough $\varepsilon$ and $\eta$ — the trajectory initialized from the uniform distribution never reaches the set of points near local maxima, and once it enters the set of points near local minima it stays there.
- The condition is on the start of the adversary's ascent and not on the weights of the network, which [[The first layer is Gaussian and the second layer random signs, at a fixed random draw]] fixes at their initialization.