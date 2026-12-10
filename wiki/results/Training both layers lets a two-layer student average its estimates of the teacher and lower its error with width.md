---
type: result
summary: When both layers of a two-layer student are trained by online SGD on teacher data, sigmoidal students reach a denoising solution whose error falls with the width for a single-unit teacher.
rigor: heuristic
provenance: published
source: "[[goldt2020dynamics]]"
locator: "Equation (15), Section 3"
models: ["[[Two-layer network]]"]
assumes: ["[[Teacher-student regression on Gaussian inputs]]", "[[One-pass SGD]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]"]
independent-of: [initialization]
about: ["[[Statistical mechanics of learning]]"]
review: draft
---

Let the labels come from a two-layer teacher on standard Gaussian inputs, as in [[Teacher-student regression on Gaussian inputs]], and let the student train by [[One-pass SGD|one-pass SGD]] on both layers, with all teacher output weights equal to a constant $v^\star$. Write $\varepsilon_g^\star$ for the asymptotic generalisation error and $\sigma$ for the standard deviation of the teacher's output noise. Then for a student with $K_1$ hidden units and a single-unit teacher ($M = 1$) with a sigmoidal activation, at small learning rate $\eta$, the asymptotic error decreases with the width,

$$\varepsilon_g^\star = \frac{\eta(\sigma v^\star)^2}{2\sqrt{3}\,K_1\pi} + O(\eta\sigma^2),$$

because SGD finds a **denoising solution**: the student's hidden units specialise onto the teacher's units in groups whose output weights sum to $v^\star$, so the student's output is a weighted average of several estimates of the teacher's output. For ReLU and linear students the paper finds experimentally that the error stays constant in $K_1$ instead.

```quote
This pattern suggests that SGD has found a set of weights for both layers where the student’s output is a weighted average of several estimates of the output of the teacher’s nodes. We call this the denoising solution and note that it resembles the solutions found in the mean-field limit of an infinite hidden layer [...] We confirmed this intuition by using an ansatz for the order parameters that corresponds to a denoising solution to solve the equations of motion (9) perturbatively in the limit of small noise to calculate $\epsilon_{g}^{*}$ for sigmoidal networks after training both layers [...] We find a particular simple result for $M=1$ in the limit of small learning rates, where: $$\epsilon_{g}^{*}=\frac{\eta(\sigma v^{*})^{2}}{2\sqrt{3}K\pi}+\mathcal{O}(\eta\sigma^{2})\,. $$ [...] This result should be contrasted with the $\epsilon_{g}\sim K$ behaviour found for SCM.
```

> [!notation]
> - $\varepsilon_g^\star$ — the asymptotic generalisation error at the end of training; the source writes it as `\epsilon_{g}^{*}`.

## Remarks

- The formula comes from an ansatz for the order parameters that corresponds to the denoising solution, solved perturbatively in the noise; the paper checks it against the ODEs integrated from random initial conditions and against SGD runs, and the case in which the student's width is an integer multiple of the teacher's is the one worked out (Section 3, Supplementary Material E).
- Convergence to the denoising solution can be slow: large students can be stuck on plateaus where their units are not evenly distributed over the teacher's units, so SGD does not always find the lowest-error solution in finite time (Section 3).
- The contrast with [[The generalisation error of a first-layer-only two-layer student grows linearly in the number of superfluous units]] is the point of the pair: the same algorithm, the same data, and a different set of trainable weights give an error that grows with the width or one that falls with it.