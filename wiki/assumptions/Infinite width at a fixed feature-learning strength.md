---
type: assumption
summary: The width and the scale of the learning rate go to infinity together, with the ratio of the scale to the square root of the width fixed, and with the number of training examples and the time of order one.
axis: regime
source: "[[bordelon2022self]]"
locator: "Section 2, Eq. (4)"
assumes: ["[[Feature-learning parameterization]]"]
review: draft
---

The widths of the hidden layers, all equal to $m$, and the scale $\gamma$ of the learning rate go to infinity together, with the ratio

$$\gamma_0=\frac{\gamma}{\sqrt{m}}$$

held fixed, and with the number $n$ of training examples and the time $t$ both of order one as the width grows. The parameters follow [[Gradient flow (definition)|gradient flow]] with learning rate $\gamma^2$, chosen so that the rate of change of the loss at $t=0$ does not depend on $\gamma$.

> [!notation]
> - $\gamma_0$ — the feature-learning strength: the ratio of the scale of the output to the square root of the width.

```quote
Following prior works on infinite-width networks [22, 1, 40, 19], we study the mean field limit

$\displaystyle N,\gamma\to\infty\ ,\quad\gamma_{0}=\frac{\gamma}{\sqrt{N}}=\mathcal{O}_{N}(1)$

(4)
As we demonstrate in the Appendix D and N, this is the only $N$-scaling which allows feature learning as $N\to\infty$. The $\gamma_{0}=0$ limit recovers the static NTK limit [7].
```

## Remarks

- The limit is the one in which the parameters move by amounts of order one: the output is divided by $\gamma\sqrt{m}$ and the learning rate is $\gamma^2$, so the two effects of the width cancel, and $\gamma_0$ is what is left.
- At $\gamma_0 = 0$ the network is its neural tangent kernel, and increasing $\gamma_0$ moves it towards the rich regime of feature learning (Section 5.2, Figure 4).
- The source writes the width as `N` and the feature-learning strength as `\gamma_0`, and calls the scaling the mean field limit; it is not the mean-field limit of a two-layer network in the sense of [[Mean-field limit]], which takes the width to infinity with the output scaled by the inverse width and keeps the neurons exchangeable.
