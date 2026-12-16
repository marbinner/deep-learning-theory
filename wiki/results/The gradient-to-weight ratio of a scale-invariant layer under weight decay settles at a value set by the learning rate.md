---
type: result
summary: For a scale-invariant layer trained by stochastic gradient descent with weight decay at a constant learning rate, the ratio of the gradient norm to the weight norm settles at the square root of two times the decay over the learning rate.
rigor: heuristic
provenance: published
source: "[[defazio2025]]"
locator: "Section 3, Eq. (1)"
assumes: ["[[Output invariant to a scaling of the weights]]", "[[Weight decay (definition)]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: [data, target, initialization, objective, regime]
uses: ["[[Effective learning rate of a scale-invariant layer]]"]
about: ["[[Weight decay]]"]
review: draft
---

Let the network satisfy [[Output invariant to a scaling of the weights]], so that the gradient $g_t$ of the loss with respect to the weight vector $v_t$ of a normalized layer is orthogonal to $v_t$, and let the layer be trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Weight decay (definition)|weight decay]] of strength $\lambda$ at the constant learning rate $\eta$:

$$v_{t+1} = v_t - \eta\, g_t - \eta\lambda\, v_t .$$

By orthogonality the squared norm follows the recurrence

$$\lVert v_{t+1}\rVert^2 = (1 - \lambda\eta)^2 \lVert v_t\rVert^2 + \eta^2 \lVert g_t\rVert^2 ,$$

and dropping the term of order $\lambda^2\eta^2$, which the source says is extremely small at the values used in practice, the stationary point of the recurrence — the value at which $\lVert v_{t+1}\rVert = \lVert v_t\rVert$ — is

$$\frac{\lVert g_t\rVert}{\lVert v_t\rVert} = \sqrt{\frac{2\lambda}{\eta}} .$$

The gradient-to-weight ratio of the layer therefore settles at a value set by the learning rate and the decay strength alone. The source derives this steady state by algebra that assumes a steady state exists, and says that the system is potentially noisy and non-stationary; it rests the prediction on experiment and reports it as highly predictive of the actual behavior of the optimization process. Since the [[Effective learning rate of a scale-invariant layer|effective learning rate]] is $\eta/\lVert v_t\rVert^2$ and the gradient scales inversely with the norm, the same balance fixes the effective learning rate; this is the steady state that [[Weight decay raises the effective learning rate of a scale-invariant layer]] describes for one step, read over a run. The source reports that on a 100-epoch ImageNet run of a ResNet-50 model with SGD at learning rate $0.1$ and decay $0.0001$, the ratios of the normalized layers, each starting from a different value, converge to this prediction and hold it for the rest of training.

```quote
We can solve for the steady state dynamics by considering the behavior when $\left\|x_{t+1}\right\|=\left\|x_{t}\right\|$:

$\displaystyle\left\|x_{t}\right\|^{2}$
$\displaystyle=\left(1-\lambda\gamma\right)^{2}\left\|x_{t}\right\|^{2}+\gamma^{2}\left\|g_{t}\right\|^{2}$

$\displaystyle=\left(1-2\lambda\gamma+\lambda^{2}\gamma^{2}\right)\left\|x_{t}\right\|^{2}+\gamma^{2}\left\|g_{t}\right\|^{2},$

$$\therefore\left(2\lambda\gamma-\lambda^{2}\gamma^{2}\right)\left\|x_{t}\right\|^{2}=\gamma^{2}\left\|g_{t}\right\|^{2}.$$

The second-order term in $\lambda$ is extremely small for values of
$\lambda$ and $\gamma$ used in practice,
and so we simplify by dropping this term, to give:

$$2\lambda\gamma\left\|x_{t}\right\|^{2}=\gamma^{2}\left\|g_{t}\right\|^{2}$$

$$\therefore\frac{\left\|g_{t}\right\|}{\left\|x_{t}\right\|}=\sqrt{\frac{2\lambda}{\gamma}}.$$
```

> [!notation]
> - $v_t$ — the weight vector of one scale-invariant layer at step $t$, as in [[Weight decay raises the effective learning rate of a scale-invariant layer]]; the source writes it `x`.
> - $g_t$ — the gradient of the loss with respect to $v_t$ at step $t$; for a scale-invariant layer it is orthogonal to $v_t$.

## Derivation

In the source, Section 3, as an algebraic computation on the recurrence of the squared norm: the SGD step with weight decay on a weight whose gradient is orthogonal to it gives the recurrence above, and setting $\lVert v_{t+1}\rVert = \lVert v_t\rVert$ and dropping the term of order $\lambda^2\eta^2$ gives the stated ratio. The source derives it within Van Laarhoven's framework, which reads the decay as setting the effective learning rate, and takes the gradient-to-weight ratio as the quantity that weight decay controls, because it controls the optimization dynamics.

## Remarks

- The derivation assumes a steady state exists in a system that is noisy and non-stationary; the source says so itself and rests the prediction on experiments, which it reports as highly predictive on ImageNet (Section 3). The ratio is a statement about where the norm settles, not about the loss: it says nothing about how far the direction has moved.
- The source writes the learning rate `γ` and the weight `x`; this wiki writes the learning rate $\eta$ ([[Notation for training]]) and the weight of a scale-invariant layer $v$, and the statement above translates both. The decay enters without the factor of one half this wiki's penalty convention uses, as in [[Weight decay raises the effective learning rate of a scale-invariant layer]].
- With momentum the effective learning rate is $\eta/(1-\beta)$ for the standard implementations, and the same balance holds with that effective rate (Section 3.1 of the source).
- The steady state is the same computation that [[Weight norm converges to its equilibrium under SGD with weight decay]] proves for the weight norm itself under assumptions on the moments of the unit gradient: there the equilibrium is the norm at which the shrink from the decay balances the growth from the gradient noise, and here the ratio at that norm is read off the same recurrence. The two statements fix the same balance from two sides: one proves where the norm goes, the other reads the ratio the norm implies.