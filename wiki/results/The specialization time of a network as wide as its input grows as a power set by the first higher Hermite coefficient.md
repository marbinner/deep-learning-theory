---
type: result
summary: "When width and input dimension grow together, single neurons of an online-trained student align with single teacher neurons after about the r-th power of the width in steps, where r is the first degree above two in the activation."
rigor: heuristic
provenance: published
source: "[[zhou2026mesoscopic]]"
locator: "Section III.3, Eqs. (13) to (19); Appendix E; Fig. 5"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Teacher network as wide as the student with Gaussian weights]]", "[[Two-layer network with fixed readouts of one over the square root of the width]]", "[[One-pass SGD with the norm of the whole weight matrix held fixed]]", "[[Width proportional to the input dimension in online learning at a vanishing learning rate]]", "[[Overlaps between neurons stay jointly Gaussian and their averages concentrate]]", "[[Squared loss]]"]
uses: ["[[Before specialization two overlap statistics describe online learning at a width proportional to the input dimension]]"]
shows: ["[[Abrupt transitions in training]]"]
models: ["[[Two-layer network]]", "[[Teacher-student setup]]", "[[Committee machine]]"]
about: ["[[Learning order from the data distribution]]", "[[Feature discovery under competition]]"]
review: draft
---

Take the setting of [[Before specialization two overlap statistics describe online learning at a width proportional to the input dimension]], and let the network have reached the plateau where it has learned the linear and the quadratic part of the teacher. Let

$$r = \min\{ k \ge 3 : \mu_k \ne 0 \}$$

be the first degree above two in the Hermite expansion of the activation. It is 3 for tanh and ELU and 4 for ReLU. **Specialization** is the time at which a positive fraction of the student neurons have an overlap of order one with single teacher neurons. The source estimates it as

$$t \asymp \frac{1}{\eta\, \mu_r^2}\; \frac{m^{1 + r/2}}{(\log m)^{(r-2)/2}} \quad \text{at a small learning rate } \eta, \qquad t \asymp \frac{m^r}{(\log m)^{r-2}} \quad \text{at the largest admissible learning rate},$$

for constants that depend on $r$ and on the activation. The number of steps is the number of examples. Since $m/d$ is fixed, powers of $m$ and of $d$ are interchangeable.

```quote
Specialization in an extensive-width network thus requires a number of samples that grows as the $r$th power of the width (equivalently, of the input dimension, since $k/d$ is fixed). For a single student neuron trained on a single teacher neuron with information exponent $r>2$, online SGD needs $\Theta(d^{r-1})$ samples up to logarithmic factors [12]. Equation 17 contains an additional factor of $k$.
```

> [!notation]
> - $r$ — the first degree above two at which the activation has a nonzero Hermite coefficient.

## Derivation

In the source. On the plateau the terms of degree one and two in the gradient vanish, and one overlap $\omega$ between a student and a teacher neuron grows as $\mathrm{d}\omega/\mathrm{d}t \asymp \eta\, \mu_r^2\, \omega^{r-1}/(m d)$. Each student neuron starts from the largest of its $m$ Gaussian overlaps, which is of order $\sqrt{\log m / m}$. Integrating from there gives the first estimate. The other terms in the equation of $\omega$ have the same order of magnitude at the start. That they do not cancel the growth on average is a further assumption (Eq. (35)), which the source supports with a simulation (Fig. 9). The normalization of the weights adds a shrinking term of order $\eta^2$, which comes from the noise of single examples. Asking that it does not stop the growth bounds the learning rate and gives the second estimate.

> [!notation]
> - $\omega$ — the overlap of one student neuron with one teacher neuron, their inner product divided by $d$.

## Remarks

- **What was checked.** At the fixed learning rate $\eta = 0.1$, for $m = d$ up to 560, the measured specialization times follow the first formula (Fig. 5). The activations in this test are sums of three Hermite polynomials, of degree 1, 2 and $r$, with $r = 3, 4, 5, 6$. The second formula is a prediction for a learning rate that shrinks with the size, and is not tested in that figure.
- **The low degrees reduce the noise.** Once the linear and quadratic parts are learned, the source argues that the noise they cause averages out, because fast dynamics hold the weights near the set where these parts are exact. This allows a larger learning rate by a factor that depends on the activation, about 75 for ReLU, and does not change the power of $m$. That the weights stay near this set is an assumption (Eq. (18)).
- **Competition.** Compared with one neuron that learns one teacher neuron, there is one more factor $m$: each student neuron has to pick one of many teacher neurons from an output in which all of them are added up.
- **The match can be wrong.** With ReLU a student neuron can align with the negative of a teacher neuron. With fixed readouts the network then stays in a configuration that is not optimal. With activations that have both odd and even higher degrees this does not happen (Fig. 6).
- After specialization the source finds no closed system of a few equations.
