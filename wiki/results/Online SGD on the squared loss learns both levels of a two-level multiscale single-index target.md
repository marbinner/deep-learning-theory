---
type: result
kind: theorem
summary: From a favourable start of constant probability, online SGD on the squared loss with both levels trained together recovers both planted filters from a number of samples linear in the patch size up to logarithms.
rigor: proved
provenance: published
source: "[[dai2026multiscale]]"
locator: "Theorem 3.1, with the formal versions Theorem D.17 and Theorem D.26"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Multiscale single-index model (definition)]]", "[[Information exponent one at every level of a multiscale single-index model]]", "[[Student with the levels and activations of a multiscale single-index target]]", "[[Favourable start of a two-level multiscale single-index model]]", "[[Squared loss]]", "[[Joint spherical online SGD on the filters of every level]]", "[[Dimension tending to infinity]]"]
shows: ["[[Weak recovery of a signal]]"]
models: ["[[Multiscale single-index model]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Role of depth in feature learning]]", "[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let the target be a [[Multiscale single-index model (definition)|multiscale single-index model]] with two levels and patch size $s$, on [[Isotropic Gaussian covariates|Gaussian inputs]] of dimension $d = s^2$, without label noise. The activation $\varphi$ of the first level has three bounded derivatives. The second level may have another activation, bounded together with its first four derivatives. Both have [[Information exponent one at every level of a multiscale single-index model|a non-zero first Hermite coefficient]]. Train a [[Student with the levels and activations of a multiscale single-index target|student of the same form]] on the [[squared loss]] by [[Joint spherical online SGD on the filters of every level|online SGD on both filters at once]].

- **Weak recovery.** For every small enough $\delta > 0$, take the learning rate $\eta = c_{\mathrm{w}}\, \delta / (s \log s)$. From a [[Favourable start of a two-level multiscale single-index model|favourable start]], with probability at least $1 - C\delta$ over the samples, there is a step at which both overlaps are above a positive constant that does not depend on $s$, and it comes after at most $C\, \eta^{-1} \log s$ steps, which is of the order of $s \log^2 s$ for a fixed $\delta$.
- **Strong recovery.** From that step on, take $\eta = c_{\mathrm{s}}/s$ with a small constant $c_{\mathrm{s}}$. For every small enough $\varepsilon > 0$, both overlaps are at least $1 - \varepsilon$ after at most $C s\,(1 + \log(1/\varepsilon))$ further steps, with an additional probability of failure of the order of $\log(1/\varepsilon)/s$ plus any fixed small amount.

The constants do not depend on $s$ or $\varepsilon$, and $s$ is large enough. Each step uses one new sample, so the number of samples in all is

$$n = O\bigl(s \log^2 s\bigr) + O\bigl(s \log(1/\varepsilon)\bigr).$$

> [!notation]
> - $\delta$ — the probability of failure allowed in the first phase, up to a constant; the learning rate is proportional to it.
> - $\varepsilon$ — the distance from one that is asked of the overlaps at the end.
> - $C$ — a constant that depends on the activations and on the constants of the favourable start, not on $s$ or $\varepsilon$.
> - $c_{\mathrm{w}}$, $c_{\mathrm{s}}$ — small constants of the learning rates of the two phases.

```quote
Conditional on $\mathcal{E}_{0}$, with probability at least $1-K\varepsilon$, there exists a time

$\displaystyle t_{\rm esc}\leq C_{\rm time}\delta^{-1}\log d$ (178)

such that

$\displaystyle\min\{\rho_{t_{\rm esc}},\chi_{t_{\rm esc}}\}\geq c_{\rm esc}.$ (179)

[...]

With the weak phase satisfies $T_{\rm esc}=O(d\log^{2}d)$, the total number of SGD samples needed to reach $Q\leq\varepsilon$ is

$\displaystyle O(d\log^{2}d)+O\left(d\log\frac{1}{\varepsilon}\right).$ (207)
```

## Proof

The source proves weak recovery in Appendix D.2 and strong recovery in Appendix D.3, after the same argument for the gradient flow of the population loss in Appendix C.

At a favourable start the drift of each overlap is proportional to the other overlap, so the two pull each other up. This drift is computed for a Gaussian proxy of the loss, in which the input of the upper level is replaced by a Gaussian vector. The replacement costs an error of the order of the largest entry of the upper filters, which is $\sqrt{\log(s)/s}$ and as large as the drift itself. A finer bound on the error through the sums of cubed entries, of the order of $s^{-1/2}$, shows that the sum of the overlaps still grows. It passes the level at which the signal dominates after a number of steps of the order of $\eta^{-1} \log s$, and both overlaps reach a constant in another number of steps of that order. The proof keeps track of the largest entry of the student's upper filter throughout.

Once both overlaps are constant, a further number of steps of order $s$ brings the filters into a region around the planted ones in which the population loss is strongly convex. The noise of the gradient falls with the distance to the planted filters there, so the squared distance halves in every period of a number of steps of order $s$.

## Remarks

- **What part of training is covered.** The time runs from the favourable start to any fixed accuracy, and it grows with the patch size. No slow final stage is left out: the target has two filters, and both are found.
- **The probability.** The formal theorem is conditional on the favourable start, whose probability under a uniform start is at least some $p_0 > 0$ and not close to one. The probability of success from a uniform start is then at least $p_0(1 - C\delta)$. The informal Theorem 3.1 states $1 - C\delta$ and leaves the condition to its assumptions.
- **The count.** The student has $2s$ parameters, so the number of samples is within logarithmic factors of the number of parameters. In terms of the input dimension it is of the order of $\sqrt{d} \log^2 d$.
- **Why two levels only.** With $L$ levels the part of the gradient that carries the target is of the order of $s^{-(L-1)/2}$ at a random start, while the first-order bounds of the proof allow corrections of the order of $s^{-1/2}$ that do not depend on the target. The two are of the same size for $L = 2$ only. For $L > 2$ the sign of the change of an overlap is not determined (Section 4 of the source).
- **The activation matters.** With the second Hermite polynomial as activation, whose first Hermite coefficient is zero, the simulations of the source show no significant progress even at a number of samples much larger than $s^2$ (Appendix A, Figure 4, $s = 64$).
- The source writes the patch size `d`, the filters `β` and `θ`, their overlaps `ρ` and `χ`, the step size `δ` and the allowed failure `ε`; this note writes $s$, $u^{(1)}$ and $u^{(2)}$, $\rho_1$ and $\rho_2$, $\eta$ and $\delta$.
