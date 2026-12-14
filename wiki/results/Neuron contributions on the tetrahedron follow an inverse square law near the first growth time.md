---
type: result
summary: Near the first predicted growth time on four tetrahedral inputs, each neuron's contribution is proportional to the inverse square of its remaining time, up to a vanishing error at fixed width.
rigor: proved
kind: theorem
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Vanishing initialization with convergent rescaled weights]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Effective number of contributing neurons]]"]
uses: ["[[Growth time of a neuron on tetrahedral inputs]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Two neurons with nearly equal [[Growth time of a neuron on tetrahedral inputs|growth times]] can contribute together. If the second neuron lags the first by as much time as the first has left, its contribution tends to a quarter of the first's.

Take [[Tetrahedral inputs with unit labels|four tetrahedral inputs with label one]] and a bias-free [[Two-layer network with an output scale|two-layer network]] of fixed finite width $m$ and output scale one,

$$f(x)=\sum_{j=1}^m a_j\varphi(w_j^\top x),\qquad \varphi(z)=z^2\tanh z.$$

Train both layers by [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared loss]]. Start each unit at $(a_j,w_j)=\varepsilon \xi_j(\varepsilon)$ with [[Vanishing initialization with convergent rescaled weights|convergent rescaled weights]]. For each unit the limiting four entries must be nonzero and one must be strictly smallest in absolute value.

Use the actual rescaled starts at each scale to compute

$$T_j=T(\xi_j(\varepsilon)),\qquad T_{\min}=\min_j T_j,\qquad g_j=\frac{T_j-T_{\min}}{\varepsilon}.$$

Fix $h>0$. At scaled time $\tau=\varepsilon^2t=T_{\min}-h\varepsilon$, let $C_j$ be the norm of the four predictions $(a_j\varphi(w_j^\top x_i))_{i=1}^4$. As $\varepsilon\to0$,

$$\frac{C_j}{\varepsilon^2}=\frac{\sqrt{61}}{8(h+g_j)^2}+O\!\left(\varepsilon\log(1/\varepsilon)\right).$$

Thus if unit one is earliest and $g_2\to g<\infty$, then $C_2/C_1\to (h/(h+g))^2$. More generally, putting $P_j=(h+g_j)^{-2}$ in the [[Effective number of contributing neurons|effective count]] gives

$$N_{\mathrm{eff}}=\frac{(\sum_j P_j)^2}{\sum_j P_j^2}+O\!\left(\varepsilon\log(1/\varepsilon)\right).$$

> [!notation]
> - $\xi_j$ — rescaled starting vector of neuron $j$, allowed to depend on the initialization scale.
> - $a_j$ — the output weight of neuron $j$.
> - $z$ — the argument of the activation.
> - $g_j$ — the gap from the earliest growth time divided by the initialization scale, with $g$ a limiting gap in those units.
> - $h$ — the time left before the first predicted divergence in units of the initialization scale on the scaled clock.
> - $P_j$ — the inverse square weight of neuron $j$ at the observation time.

```figure
id: neuron-competition
title: How much the second neuron contributes as its growth time falls behind
about: The inverse square law gives the limiting ratio (h/(h + g))² of the second prediction norm to the first for gaps g from 0 to 9. Time left is measured in units of ε on the scaled clock. The first neuron has h such units left, the second h + g. The vertical line marks equal gap and time left, where the ratio is one quarter.
x: gap *g* in units of *ε* | 0 .. 9
y: contribution ratio | 0 .. 1
control: h | time left *h* | 0.25 .. 4 step 0.25 | 1
series: limiting ratio | (h/(h+x))^2
rule: x = h | one quarter
```

For one earliest unit and $m-1$ others tied a time $\Delta$ later, take $h=1$. The predicted count reduces to $(1+(m-1)\gamma)^2/(1+(m-1)\gamma^2)$ with $\gamma=(1+\Delta/\varepsilon)^{-2}$. This is the leading term at a finite scale. The error bound is asymptotic.

> [!notation]
> - $\Delta$ — common difference between each later growth time and the earliest one.
> - $\gamma$ — predicted contribution ratio for the tied later units.

```figure
id: neuron-competition-count
title: Effective number of neurons against initialization scale
about: The inverse square prediction at h = 1 for one earliest unit and all others tied a time Δ later. The scale ε runs from 0.00001 to 0.01. The plot uses the leading term at each scale and does not simulate a network.
x: initialization scale *ε* | 0.00001 .. 0.01 | log
y: predicted count | 1 .. 256 | log
control: m | width *m* | 2, 4, 16, 64, 256 | 64
control: gap | time gap *Δ* | 0 .. 0.01 step 0.0001 | 0.001
let: ratio = (1 + gap/x)^(-2)
series: effective count | (1 + (m-1)*ratio)^2/(1 + (m-1)*ratio^2)
rule: y = m | width
```

## Proof

**Scaled field.** Write $q_j=(a_j,w_j)/\varepsilon$, $r_j=\lVert q_j\rVert_\infty$ and $M=\max_j r_j$. Primes denote derivatives in $\tau$. The average of $(w^\top x_i)^3$ over the four inputs is $c w_1w_2w_3$, with $c=2/\sqrt{3}$ and subscripts here indexing coordinates. Indeed the mixed product is the only term whose signs do not cancel. Differentiating the output weight times this average gives the leading field on all four coordinates,

$$q'_{jk}=c\prod_{i\ne k}q_{ji}+E_{jk},\qquad
|E_{jk}|\le \kappa_0 r_j^3(\varepsilon^2r_j^2+\varepsilon^4 M^4),\quad k=1,\ldots,4.$$

Here the product runs over the other three coordinates. The bound holds for $\varepsilon M$ small. In the exact negative gradient each prediction derivative is multiplied by $1-f(x_i)$ and averaged. The expansions $\varphi(z)=z^3+O(z^5)$ and $\varphi'(z)=3z^2+O(z^4)$ give the first error term after division by $\varepsilon^3$. At fixed width $|f(x_i)|=O(\varepsilon^4 M^4)$ gives the second.

**Entering the region of growth.** Let $J$ index the units whose limiting growth time is smallest. These limits exist by continuity of the integral defining $T$ near each limiting start. Its three squared differences stay positive there and the tail is bounded by an integrable multiple of $u^{-3}$. Denote the least limiting time by $T_0$. For the leading field alone the squared coordinate differences are constant. As a unit approaches divergence its four magnitudes grow without bound with ratios tending to one, and their signs settle to a pattern with positive product, by the derivation of the growth time.

Choose a fixed $\tau_0<T_0$ sufficiently close to $T_0$. Up to $\tau_0$ the leading trajectories from the limiting starts are bounded. On that interval the leading trajectories from the actual rescaled starts converge to them. The full trajectories differ from the latter by $O(\varepsilon^2)$, by the field bound and the Grönwall inequality on a fixed bounded neighbourhood, which this estimate prevents them from leaving. For each $j\in J$ at $\tau_0$ all four magnitudes can therefore be made large with their smallest above $0.9r_j$ and their sign product positive. The remaining units stay bounded through the observation time. Indeed their sizes at $\tau_0$ are bounded independently of how close it is to $T_0$, and $r'_j\le \kappa_1 r_j^3$ holds almost everywhere while $\varepsilon M$ is small. Choose the remaining interval shorter than half the blow-up time of this scalar upper bound.

**Controlling the approximation.** Fix a large constant $A$ and stop at the earlier of the observation time and $M=A/\sqrt{\varepsilon}$. For each $j\in J$ work first while all four magnitudes exceed $r_j/2$. Each signed magnitude increases, since the leading product points outwards and the relative error is $O(\varepsilon)$ up to the stop. Thus $r'_j$ is bounded above and below by positive constants times $r_j^3$ almost everywhere. The common leading term in the derivatives of any two squares cancels, leaving

$$\left|(q_{ji}^2-q_{jk}^2)'\right|
\le \kappa_2\varepsilon^2 r_j^4(r_j^2+1).$$

Integrating with $\mathrm{d}\tau\le \kappa_3\,\mathrm{d}r_j/r_j^3$ bounds the change in a squared difference by $\kappa_4\varepsilon^2(r_j^4+r_j^2)$. This is bounded, and divided by $r_j^2$ it is $O(\varepsilon)$. The initial relative spread of the squares is at most $1-0.9^2$ and its contribution can only decrease. Hence no magnitude reaches $r_j/2$. These estimates hold to the stop, with constants allowed to depend on $A$.

**Remaining time.** In this region the time to divergence of the leading equation from $q$ is

$$D(q)=\frac{1}{2c}\int_0^\infty\frac{\mathrm{d}\zeta}{\sqrt{\prod_{k=1}^4(q_k^2+\zeta)}}.$$

Indeed $\zeta$ is the common increase of the squares and its derivative in the leading field is twice $c$ times the product of the magnitudes. Along that field $D$ decreases at rate one. The integral is smooth away from zero coordinates by differentiation under the integral, and homogeneous of degree $-2$. Thus $\lVert\nabla D(q_j)\rVert=O(r_j^{-3})$ by compactness after dividing by $r_j$. The perturbation to its time derivative is at most $\kappa_5\varepsilon^2(r_j^2+1)$. Integrating with the same growth bound and using the comparison at $\tau_0$ gives, for every $j\in J$,

$$D(q_j)=T_j-\tau+O\!\left(\varepsilon^2\log(1/\varepsilon)\right).$$

An earlier stop at the size bound would have to come from a unit in $J$. For it the integral gives $D\le 2/(c r_j^2)=2\varepsilon/(cA^2)$, whereas $T_j-\tau\ge h\varepsilon$. Taking $2/(cA^2)<h/2$ rules this out for small $\varepsilon$. In particular the full flow exists to the prescribed time.

**Contributions.** Put $\beta_j=T_j-\tau=\varepsilon(h+g_j)$ at observation. For $j\in J$, $\beta_j\to0$ and $\beta_j\ge h\varepsilon$. The integral bounds $1/(2c r_j^2)\le D\le 2/(c r_j^2)$ give $r_j^{-2}$ of order $\beta_j$. The bounded squared differences now give $q_j/r_j=s_j+O(\beta_j)$ for a vector $s_j$ of signs with positive product. Since $D(s_j)=1/(2c)$, smoothness and the remaining-time estimate yield

$$r_j^2=\frac{1}{2c\beta_j}\left(1+O(\beta_j+\varepsilon\log(1/\varepsilon))\right).$$

For each vertex, take the dot product of the last three signs with that vertex, cube it and multiply by the output sign. Since the four signs have positive product, the resulting vector is a permutation of $(3\sqrt{3},-1/(3\sqrt{3}),-1/(3\sqrt{3}),-1/(3\sqrt{3}))$. Its norm is $2\sqrt{61}/3$. The relative Taylor error in the prediction norm is $O(\varepsilon^2 r_j^2)=O(\varepsilon)$. Therefore

$$\frac{C_j}{\varepsilon^2}=\frac{2\sqrt{61}}{3}\frac{\varepsilon^2}{4c^2 \beta_j^2}
\left(1+O(\beta_j+\varepsilon\log(1/\varepsilon))\right).$$

The term involving $\beta_j$ contributes at most order $\varepsilon$ in absolute error since $\varepsilon^2/\beta_j\le\varepsilon/h$. For units outside $J$, both the scaled norm and the predicted term are $O(\varepsilon^2)$. This proves the norm formula. At least one $P_j=h^{-2}$ and none exceeds it. The ratio and effective count follow by division with denominators bounded away from zero. ∎

> [!notation]
> - $r_j$ — maximum absolute coordinate of rescaled unit $j$.
> - $A$ — constant in the temporary upper bound on rescaled size.
> - $M$ — maximum of the $r_j$ over the network.
> - $E$ — the error in the scaled differential equation.
> - $\kappa_0$, $\kappa_1$, $\kappa_2$, $\kappa_3$, $\kappa_4$, $\kappa_5$ — positive bounds independent of the initialization scale.
> - $J$ — indices of units whose limiting growth time is smallest.
> - $D$ — time remaining in the leading equation on the region of positive sign product.
> - $\zeta$ — common increase in the squared coordinates in the integral for remaining time.
> - $\beta_j$ — remaining time of neuron $j$ according to its original growth time.
> - $s_j$ — vector of four eventual coordinate signs of unit $j$.

## Remarks

Here the observation time is fixed from the start. A [[The first prediction threshold on the tetrahedron selects the earliest neurons in equal shares|corollary]] treats a stopping time selected by the network's output. The error constants here can depend on width, the limiting starts and $h$. The estimate need not hold uniformly as width grows or as $h$ goes to zero.
