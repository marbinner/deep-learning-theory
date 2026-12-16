---
type: result
summary: On the neural quadratic model of one training example, the loss rises to at least order m(*ηλ₀* − 2)²/log m and then falls, for a learning rate in the band [(2 + *ε*)/*λ₀*, (4 − *ε*)/*λ₀*].
rigor: proved
kind: theorem
provenance: published
source: "[[zhu2024quadratic]]"
locator: "Theorem 1"
assumes: ["[[Neural quadratic model (definition)]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Width much larger than the data]]", "[[Bounded inputs and labels]]", "[[Learning rate above the initial stability threshold]]"]
independent-of: ["target"]
about: ["[[Catapult phase]]"]
models: ["[[Two-layer network]]"]
review: draft
---

Train the [[Neural quadratic model (definition)|neural quadratic model]] of a two-layer fully connected ReLU network of width $m$ with the [[Squared loss|squared loss]] on a single training example $(x, y)$ by full-batch [[Gradient descent (definition)|gradient descent]] at fixed step size $\eta$, with the input and label bounded, $\lVert x\rVert = O(1)$ and $|y| = O(1)$, and the width much larger than the data, $m \gg \max\{d, n\}$ ([[Width much larger than the data]]). Let $\lambda_0$ be the tangent kernel at initialization and let the learning rate be super-critical, $\eta \in \left[\frac{2+\varepsilon}{\lambda_0}, \frac{4-\varepsilon}{\lambda_0}\right]$ with $\varepsilon = \Theta(\log m / \sqrt{m})$ ([[Learning rate above the initial stability threshold]]). Then the [[Catapult mechanism|catapult]] happens: with high probability over the random initialization, the loss increases to the order $\Omega\!\left(\frac{m(\eta\lambda_0-2)^2}{\log m}\right)$ and then decreases to $O(1)$.

> [!notation]
> - $\lambda_0$ — the tangent kernel of the model at initialization, a scalar for a single training example.
> - $\varepsilon$ — the width-dependent margin by which the learning rate stays away from the two ends of the band.

```quote
#### Theorem 1 (Catapult dynamics on a single training example) .
Consider training the NQM Eq. (10) with squared loss on a single training example by GD. With a super-critical learning rate $\eta\in\left[\frac{2+\epsilon}{\lambda_{0}},\frac{4-\epsilon}{\lambda_{0}}\right]$ where $\epsilon=\Theta\left(\frac{\log m}{\sqrt{m}}\right)$, the catapult happens: with high probability over random initialization, the loss increases to the order of $\Omega\left(\frac{m(\eta\lambda_{0}-2)^{2}}{\log m}\right)$ then decreases to $O(1)$.
```

```figure
id: catapult-spike-height
title: The lower bound of the catapult spike height against the learning rate in units of the inverse initial curvature
about: The lower bound of Theorem 1 of [[zhu2024quadratic]] (Quadratic models for understanding catapult dynamics of neural networks, Zhu, Liu, Radhakrishnan and Belkin, ICLR 2024), quoted in [[The neural quadratic model shows the catapult on one training example]]: on the neural quadratic model of one training example, for the learning rate *η* in the band from (2 + *ε*)/*λ₀* to (4 − *ε*)/*λ₀* with *ε* = Θ(log *m*/√*m*), the loss increases to the order Ω(m(*ηλ₀* − 2)²/log *m*) and then decreases to O(1). The curve is the quantity inside that Ω, m(*r* − 2)²/log *m* with *r* = *ηλ₀*: a lower bound on the spike the loss rises to, not the loss itself. It is drawn over *r* from 1.5 to 4.5 on a linear axis for the width *m* the control sets, and left blank outside the band [2, 4] of *r*, which is Theorem 1's band up to the margin *ε* that vanishes with the width. These are the formulas of the theorem, not a simulation.
x: learning rate *r* = *η*·*λ₀* | 1.5 .. 4.5
y: lower bound on the spike *m*(*r* − 2)²/log *m* | 0 .. 4500
control: m | width *m* | 1000 .. 10000 step 500 | 8000
let: h = m * (x - 2)^2 / ln(m)
series: lower bound on the spike | if(x >= 2, if(x <= 4, h, nan), nan)
rule: x = 2 | the critical rate *r* = 2, *η* = 2/*λ₀*
rule: x = 4 | the maximum rate *r* = 4, *η* = 4/*λ₀*
```

## Proof

In the source, Section 3.1. The dynamics of the model's output $f_{\mathrm{quad}}(t)$ and its tangent kernel $\lambda(t)$ reduce, under the change of variables of the source, to two equations in non-negative auxiliary quantities that the source tracks through an increasing phase and a decreasing phase; the full equations are in the source's Eqs. (13) and (14).

## Remarks

- The source states the result for the neural quadratic model of a two-layer fully connected ReLU network, with the dynamics equations (11) and (12) derived in its Appendix B.1; the two-layer linear network of [[lewkowycz2020large]] is the special case with the linear feature term zero ([[The curvature of the one-sample linear network falls during the catapult phase]] states that model directly).
- The margin $\varepsilon$ vanishes with the width, so the band of learning rates is $\left[\frac{2}{\lambda_0}, \frac{4}{\lambda_0}\right]$ up to $O(\log m/\sqrt{m})$; the source's $\eta_{\max} = 4/\lambda_0$ is the same maximum as the linear network's.
- The peak height $\Omega\!\left(m(\eta\lambda_0-2)^2/\log m\right)$ grows with the width. This growth is the note's own reading of the formula: the source argues elsewhere that the optimization path of the network $f$ grows with $m$, since otherwise it would stay in a ball in which $f$ is approximated by its linearization, whose dynamics diverge, so that $f$ would diverge too (its Section 1); it does not link this argument to the height of the NQM spike.
- The theorem bounds the training loss of the neural quadratic model on the single training example; the source's evidence about generalization is empirical, in its Section 4.
- The source states the initialization in its Section 3: the first-layer weights are drawn from $\mathcal{N}(0, I_d)$ and the second-layer weights from $\operatorname{Unif}\{-1, 1\}$ independently; with high probability over it, $|\lambda_0| = \Theta(1)$ and the output at initialization is $O(1)$.