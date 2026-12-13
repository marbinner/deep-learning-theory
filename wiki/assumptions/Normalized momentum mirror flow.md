---
type: assumption
summary: "Training follows normalized momentum mirror flow: an exponential moving average of the normalized gradient with time scale tau drives the mirror coordinates."
axis: algorithm
source: "[[yang2026implicit]]"
locator: "Eq. (6)"
review: draft
---

Training follows **normalized momentum mirror flow** (NMMF) with respect to a smoothed mirror potential $\psi$: with $b(w)$ the gradient of the training loss at $w$ divided by its dual norm $\lVert \cdot \rVert_{\psi,\star}$, and $\theta(t)$ the mirror coordinate $\nabla \psi(w(t))$, the trajectory satisfies

$$\tau \, \dot{m}(t) = b(w(t)) - m(t) , \qquad \dot{\theta}(t) = - m(t) ,$$

for an exponential-moving-average time scale $\tau > 0$. The first equation is a continuous representation of an exponential moving average of the normalized gradients; the second is the mirror update. The source writes the flow's variables as `m(t)`, `\theta(t)` and `w(t)`.

```quote
We also study the corresponding continuous dynamics with an EMA time scale
$\tau>0$, namely normalized momentum mirror flow (NMMF):

$\displaystyle\tau\dot{m}(t)=b(w(t))-m(t),$

(6)

$\displaystyle\dot{\theta}(t)=-m(t),$

$\displaystyle\theta(t):=\nabla\psi(w(t)).$

[...]

The first equation gives a continuous representation of an EMA
(Belotto da Silva and Gazeau 2020; Barakat and Bianchi 2021; Gronich and Vardi 2026); for
$0\leq s\leq t$, its solution is

$$m(t)=e^{-(t-s)/\tau}m(s)+\frac{1}{\tau}\int_{s}^{t}e^{-(t-r)/\tau}b(w(r))\,\mathrm{d}r,$$
```

> [!notation]
> - $\tau$ — the time scale of the exponential moving average of the normalized gradient in the flow.
> - $\beta$ — the momentum parameter: here the time-varying one $\tau / (\tau + \eta_t)$ that the implicit Euler discretization of the flow gives.
> - $\psi$ — the smoothed mirror potential of [[Absolutely homogeneous smoothed mirror potential]], whose gradient gives the mirror coordinate.

## Remarks

- Discretizing the first equation by the implicit Euler method with step size $\eta_t$ gives the momentum parameter $\beta_t = \tau / (\tau + \eta_t)$ of [[Normalized momentum mirror descent]]; the source analyses that choice in its Appendix D.2.
- At every $\tau > 0$ the flow is the same object with a different weighting of the past gradients; the source proves that the selected direction does not depend on $\tau$ ([[Normalized momentum mirror flow converges to the maximum-margin direction of the mirror geometry]]).
- The source analyses this flow for the smoothed potential of [[Absolutely homogeneous smoothed mirror potential]]; its global existence ([[Normalized momentum mirror flow is globally defined]]) is proved under the loss, the potential and the separability assumptions alone, and does not use the smoothing: the vector field is continuous and the solution stays bounded on finite intervals.
