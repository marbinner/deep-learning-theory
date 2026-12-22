---
type: result
summary: "In a model with one weight for each input direction, the time to learn one Hermite polynomial is an integral that scales as the inverse square root of the kernel eigenvalue; wide networks match it on linear and nearly on quadratic targets."
rigor: heuristic
provenance: published
source: "[[turnbull2026feature]]"
locator: "Section 3, Eqs. (6) to (8), and Appendix D"
assumes: ["[[Centred Gaussian inputs with any positive definite covariance]]", "[[A single multivariate Hermite polynomial as the target]]", "[[Two-layer network (definition)]]", "[[A multiple of the identity as the feature map and a zero readout]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite-width limit]]"]
uses: ["[[Hermite eigensystem]]"]
quantity: ["[[Time to a specified drop in population risk]]"]
about: ["[[Learning order from the data distribution]]", "[[Spectral bias]]"]
models: ["[[Two-layer network]]"]
supports: ["[[The time a network needs to learn one Hermite polynomial follows the inverse square root of its kernel eigenvalue]]"]
review: draft
---

Let the inputs be centred Gaussian with the variances $\gamma_1,\dots,\gamma_d$ in their principal directions, all much smaller than one. The target is one member $h_\alpha$ of the [[Hermite eigensystem]], with the eigenvalue $\mu_\alpha=c_{\lvert\alpha\rvert}\prod_i\gamma_i^{\alpha_i}$. The source replaces the two-layer network by a model with one weight $\omega_i$ for each input direction and one output weight $\zeta$, trained by gradient flow on

$$\mathcal{L}=\tfrac12\Bigl(1-\sqrt{\mu_\alpha}\;\zeta\prod_i\omega_i^{\alpha_i}\Bigr)^2 .$$

From [[A multiple of the identity as the feature map and a zero readout|a zero output weight]] the solution has $\omega_i^2=\alpha_i\zeta^2+\omega_{i,0}^2$. Leaving out the last part of training, in which the bracket goes to zero, gives the time

$$T_\alpha\approx\frac1{\sqrt{\mu_\alpha}}\int_0^{\zeta_{\mathrm{f}}}\frac{\mathrm{d}\zeta}{\prod_i\bigl(\alpha_i\zeta^2+\omega_{i,0}^2\bigr)^{\alpha_i/2}} ,$$

where $\zeta_{\mathrm{f}}$ is the value of the output weight at the end of training. From the total degree 2 on it can be replaced by infinity. So **for a given shape of the target the time is proportional to $\mu_\alpha^{-1/2}$**, up to a logarithm for linear targets. The source reports that the times of a wide two-layer network agree with the formula for linear targets and nearly so for quadratic ones.

```quote
In short, we define the effective optimization time by having $b$ reach its final value, [...] We experimentally validate that MLPs learn target functions in an amount of gradient steps defined by Equation 8, finding great agreement with results summarized in the right side of Figure 1.
```

> [!notation]
> - $\gamma_i$ — the variance of the inputs along the $i$-th principal direction.
> - $\alpha$ — the multi-index of the target: $\alpha_i$ is its degree in the $i$-th principal component, and $\lvert\alpha\rvert$ its total degree.
> - $h_\alpha$ — the target, a product of normalized Hermite polynomials.
> - $c_{\lvert\alpha\rvert}$ — the coefficient of this degree of the kernel of the activation, as in [[Hermite eigensystem]].
> - $\mu_\alpha$ — the eigenvalue that belongs to the target.
> - $\omega_i$ — the weight of the model on direction $i$, with the value $\omega_{i,0}$ at the start; the source writes it `a_i`.
> - $\zeta$ — the output weight of the model; the source writes it `b`. $\zeta_{\mathrm{f}}$ is its value at the end.
> - $T_\alpha$ — the time to learn the target: the learning rate times the number of steps; the source writes it `τ`.

## Derivation

- **From the network to the model.** The source replaces the units by polynomial features of a trained linear map of the inputs, keeps that map diagonal by a parity argument, and drops all terms but those of lowest order in the variances (Sections 1 to 3, Appendix B). It says that this is not a rigorous chain of approximations.
- **From the model to the time.** The derivatives of $\zeta^2$ and $\omega_i^2/\alpha_i$ are equal, which gives $\omega_i$ in terms of $\zeta$. While the bracket in the loss is close to one, $\dot\zeta=\sqrt{\mu_\alpha}\prod_i\omega_i^{\alpha_i}$, and the integral follows (Appendix D).

## Remarks

- **Shapes of the same degree.** With equal weights at the start, the integral for the square of one direction is smaller than the one for a product of two directions by the factor $\sqrt2$, at the same $\mu_\alpha$.
- **The experiment.** A network of width 8192 with a shifted SiLU activation on inputs of dimension 100, whose variances are proportional to $(i+6)^{-1.8}$, trained with the learning rate 0.01 on fresh batches of 4000. The source reports a slight disagreement for quadratic targets on directions of large variance. Cubic and higher targets were not trained, because the predicted times were too long (Appendix A).
- **Units that go ahead.** On the sum of two quadratic terms a small group of units grows ahead of the rest and the network learns earlier than the model says (Appendix E, Fig. 8).
- The source has $\mu_\alpha$ in the form $\tilde c_\alpha^2$ and does not call it an eigenvalue in this formula.
