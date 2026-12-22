---
type: result
summary: "On fresh noisy copies of a planted matrix the limit equations of Adam keep a positive alignment at larger learning-rate constants than those of SGD and momentum, once the signal is above a constant."
rigor: proved
kind: proposition
provenance: published
source: "[[jagannath2026highdimensional]]"
locator: "Proposition 3.1; Table 1; Proposition 8.4"
assumes: ["[[A fresh noisy copy of the planted tensor at every step]]", "[[Online batches from the data distribution]]", "[[Learning rate of order one over the input dimension]]", "[[Weights, teachers and class means spread over the coordinates]]", "[[Squared loss]]", "[[A number of online steps of order one over the learning rate]]"]
uses: ["[[Moving-average online algorithm]]"]
proof-uses: ["[[Momentum, Adam and Muon drive closed summary statistics along an ordinary differential equation]]"]
models: ["[[Tensor PCA]]"]
about: ["[[Effective dynamics of summary statistics]]"]
quantity: ["[[Order parameter]]"]
review: draft
---

Minimize $\lVert M_t - \theta\theta^\top \rVert^2$ on fresh copies of a planted matrix with $\eta = c_\eta/d$. Let $a_t$ be the cosine of the angle between the weights and the planted vector in the limit $d \to \infty$, with $\lVert\theta_0\rVert \to 1$ and $a_0 \in (0,1)$. For Adam, let the constant under the square root go to zero after the dimension has gone to infinity. As the time $t = \eta \times$ steps goes to infinity in the limit equations, the alignment tends to

$$\sqrt{\Bigl(1 - \frac{c_\eta}{\beta}\Bigr)_+} \text{ (SGD)}, \qquad \sqrt{\Bigl(1 - \frac{c_\eta}{(1-\kappa)\beta}\Bigr)_+} \text{ (momentum)}, \qquad \sqrt{\Bigl(1 - \frac{\varrho\, c_\eta}{\beta^{3/2}}\Bigr)_+} \text{ (Adam)}.$$

The constant $\varrho > 0$ depends only on the two decay rates of Adam. Suppose that $\beta > \varrho^2$, that the decay rate of momentum is positive and that the decay rates of Adam meet the two inequalities named in the remarks.

- If $\beta \le c_\eta < \beta^{3/2}/\varrho$, Adam ends with a positive alignment, and SGD and momentum end with none.
- If $c_\eta < \min(c_\star, 1)\,\beta$ and $a_0$ is small enough, SGD is ahead of Adam at first. The two paths cross at a finite time, and Adam ends ahead.

```quote
then ADAM converges to the learned equilibrium with positive alignment, whereas online SGD and SGD-M lose alignment:
[...]
then for all sufficiently small $a_{0}>0$, online SGD strictly dominates ADAM on some interval $(0,t_{0}]$. There is a finite crossing time $t_{\mathrm{crs}}>t_{0}$, after which
```

> [!notation]
> - $a_t$ — the alignment: the cosine of the angle between the weights and the planted vector, at time $t$ of the limit equations.
> - $\kappa$ — the decay rate of momentum, whose update is the sum of past gradients with weights $1, \kappa, \kappa^2, \dots$
> - $\varrho$ — a constant that depends only on the two decay rates of Adam.
> - $c_\star$ — a second positive constant that depends only on the two decay rates of Adam. The remarks give it in the symbols of the source.

```figure
id: planted-matrix-alignment
title: Alignment with a planted matrix after long training, against the learning rate
about: The three formulas of the statement for the alignment that the limit equations reach from a start with positive overlap. The constant of Adam depends on its two decay rates in the source; here it is a free control. The curves are limits of high dimension and then of long time, and not a simulation.
x: learning-rate constant | 0 .. 6
y: alignment in the end | 0 .. 1
control: beta | signal-to-noise ratio *β* | 0.5 .. 4 step 0.25 | 2
control: kappa | decay rate of momentum *κ* | 0 .. 0.9 step 0.1 | 0.5
control: rho | constant of Adam *ϱ* | 0.2 .. 1.4 step 0.05 | 0.5
series: SGD | sqrt(max(0, 1 - x / beta))
series: SGD with momentum | sqrt(max(0, 1 - x / ((1 - kappa) * beta)))
series: Adam | sqrt(max(0, 1 - rho * x / beta ^ 1.5))
```

## Proof

Section 8 of the source. The overlap and the squared norm close for all three algorithms, with equations of one form in which only two coefficients differ. In the variables $a_t$ and $\lVert\theta\rVert$ the fixed points can be written down. For SGD and momentum the source takes their stability from earlier papers. For Adam its proof computes the fixed points and says which are stable, without an argument that every path reaches them, although Section 3.1 speaks of global convergence. The crossing follows from the order of the initial speeds, the order of the limits and continuity.

## Remarks

- **What is compared.** The algorithms run at the same learning-rate constant $c_\eta$ for the same number of steps. Every one of the three alignments tends to one as $c_\eta \to 0$. The statement is about what a given learning rate costs, not about the algorithms at their best learning rates.
- **How long it covers.** The convergence to the equations is for $O(d)$ steps. The limit of long time is taken in the equations afterwards. The start has an overlap of order one: a random start has none in this limit.
- The source writes $\varrho$ as `ζ = κ_2/(2√2 κ_1)`, where `κ_1` and `κ_2` are expectations over a sequence of Gaussian variables (Eqs. (8.3) and (8.4)). The two inequalities on the decay rates are `κ_1 < 2√2` and `κ_2 < 8`, and $c_\star$ is `(8 - 2√2 κ_1)/(8 - κ_2)`. The decay rate of Adam's second average has to be positive. It writes the decay rate of momentum as `β` and the signal-to-noise ratio as `λ`.
- **The population risk.** For $\beta > \varrho^2$ and $c_\eta < \beta$ the risk of Adam in the end is below that of SGD. If in addition $c_\eta < c_\star$ and $a_0$ is small enough, SGD has the lower risk at first, and the two risks cross as well (part (iii)).
- Only Adam needs a start and a planted vector that are spread over the coordinates. The equations of SGD and momentum hold without this.
- Proposition 8.4 of the source calls the point of zero alignment unstable also for learning rates at which Proposition 3.1 and Table 1 say that the alignment tends to zero. This note follows the latter two.
