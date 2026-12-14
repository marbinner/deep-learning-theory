---
type: result
summary: At the first prediction of a prescribed multiple of the initial variance, the largest individual contribution as a fraction of that threshold falls linearly to zero as width times variance divided by log width increases.
rigor: proved
kind: corollary
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Width tending to infinity at a fixed depth]]", "[[Independent Gaussian weights with a common scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Growth time of a neuron on tetrahedral inputs]]"]
uses: ["[[Width changes the effective count before it changes the first prediction on the tetrahedron]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Take the [[Tetrahedral inputs with unit labels|tetrahedron with unit labels]] and the bias-free two-layer network $f(x)=\sum_{j=1}^m a_j\varphi(w_j^\top x)$ with $\varphi(z)=z^2\tanh z$. Train both layers by [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared loss]]. Use [[Independent Gaussian weights with a common scale|independent Gaussian weights]] with common standard deviation $\varepsilon$. Let $m\to\infty$ with $c=2/\sqrt{3}$, $\nu=\log m$ and

$$\kappa_m=\frac{4c\,m\varepsilon^2}{\nu}\to\kappa\in[0,\infty).$$

For fixed $\gamma>0$, let $t_\gamma$ be the first time a training prediction has absolute value $\gamma\varepsilon^2$. At that time, write $v_{ji}$ for the contribution of neuron $j$ to the prediction on input $i$. With probability tending to one the crossing exists. In probability,

$$c\nu\varepsilon^2 t_\gamma\to\frac{\gamma}{\max(\gamma,\kappa)},\qquad
\frac{\max_{j,i}|v_{ji}|}{\gamma\varepsilon^2}\to\max(1-\kappa/\gamma,0).$$

For $\kappa<\gamma$ the earliest unit by [[Growth time of a neuron on tetrahedral inputs|growth time]] supplies the largest absolute contribution with probability tending to one. There is a finer time estimate,

$$\frac{T_{(1)}-\varepsilon^2t_\gamma}{\varepsilon}\to
\sqrt{\frac{3\sqrt{3}}{4c^2(\gamma-\kappa)}}.$$

For $\kappa\ge\gamma$ the predictions on **all four** inputs divided by $\gamma\varepsilon^2$ tend to one. No single neuron supplies a positive limiting fraction of the threshold.

> [!notation]
> - $a_j$ — output weight of neuron $j$.
> - $z$ — argument of the activation.
> - $\varepsilon$ — common standard deviation at initialization.
> - $\nu$ — natural logarithm of the width.
> - $\kappa_m$ — scaled product of width and variance, with limit $\kappa$.
> - $\gamma$ — threshold in units of the initial variance.
> - $v_{ji}$ — prediction of neuron $j$ on input $i$, including its output weight.

```figure
id: tetrahedron-width-transition
title: The largest neuron at the first prediction threshold
about: Limits in the first crossing corollary as the scaled width times variance κ runs from 0 to 3. The largest individual prediction is divided by the threshold γ times the initial variance. The crossing time is multiplied by c log(m) times the initial variance.
x: scaled width times variance *κ* | 0 .. 3
y: limiting value | 0 .. 1.06
control: threshold | threshold factor *γ* | 0.5 .. 2 step 0.25 | 1
series: largest contribution fraction | max(1 - x/threshold, 0)
series: scaled crossing time | threshold/max(threshold,x)
rule: x = threshold | transition
```

## Proof

Work in scaled time $\tau=\varepsilon^2 t$ and order neurons by growth time. We use the uniform estimates from the [[Width changes the effective count before it changes the first prediction on the tetrahedron|theorem on the sum of the slower neurons]]. Through $T_{(1)}-h\varepsilon$ for any fixed $h>0$, the signed contribution of all units except the first at each vertex, divided by $\varepsilon^2$, is

$$4c^2m\varepsilon^2\tau+o(1)=\kappa_m c\nu\tau+o(1).$$

All errors in this proof vanish in probability. The maximum absolute contribution of any one of those units divided by $\varepsilon^2$ vanishes uniformly, by $r_j\le\nu^2$ and the cubic bound. The network predictions start below threshold with probability tending to one. Indeed the displayed expression tends to zero at zero, and the first unit also has initial scaled prediction of order at most $\varepsilon^2\nu^2$ with high probability.

At $\tau=T_{(1)}-h\varepsilon$, $c\nu\tau\to1$. Up to a permutation, the first unit's predictions divided by $\varepsilon^2$ tend to

$$\left(J(h),-J(h)/27,-J(h)/27,-J(h)/27\right),\qquad
J(h)=\frac{3\sqrt{3}}{4c^2h^2}.$$

Hence the largest absolute network prediction divided by $\varepsilon^2$ tends to $\kappa+J(h)$, uniformly on compact intervals of positive $h$. At all earlier times the first unit's absolute contributions in these units are bounded above by $J(h)+o(1)$. Indeed $r_1$ increases, $|v_{1i}|\le3\sqrt{3}\,\varepsilon^4r_1^4$ and $2ch\varepsilon r_1^2\to1$ at that endpoint.

**Below the transition.** If $\kappa<\gamma$, choose $h$ on either side of the unique solution to $\kappa+J(h)=\gamma$. At the larger $h$, the earlier-time bounds exclude a crossing up to that time. At the smaller $h$, the threshold is exceeded. Continuity traps the first crossing, giving the finer estimate. The uniform limits give the contribution and time formulas.

**Above the transition.** If $\kappa>\gamma$, consider any fixed interval $0\le c\nu\tau\le s_0<1$ containing $\gamma/\kappa$ in its interior. It ends before $T_{(1)}-h\varepsilon$ with high probability for every fixed $h$. Taking $h$ arbitrarily large in the earlier-time bound makes the first contribution vanish uniformly on this interval. Thus all four scaled predictions follow $\kappa c\nu\tau$ up to a vanishing error. Bracketing $\gamma/\kappa$ gives the conclusion.

**At the transition.** If $\kappa=\gamma$, the same argument excludes a crossing on any such interval ending at $s_0<1$. But for each fixed $h>0$ the limit at $T_{(1)}-h\varepsilon$ exceeds the threshold. Thus the rescaled crossing time tends to one. Taking arbitrarily large fixed $h$ again shows that the first contribution vanishes at the crossing. The other units together supply the full threshold at each vertex. ∎

> [!notation]
> - $h$ — time left before the first growth time in units of the initial standard deviation on the scaled clock.
> - $J(h)$ — limiting largest absolute prediction of the earliest unit in units of the initial variance at remaining scaled time $h\varepsilon$.
> - $s_0$ — fixed endpoint strictly between zero and one for time measured in units of $1/(c\nu)$ on the scaled clock.

## Remarks

The threshold tends to zero. This result concerns the start of training. It gives neither the number of different features learned nor their importance at a fixed positive prediction threshold.
