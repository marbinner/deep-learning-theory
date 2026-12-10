---
type: result
summary: In a soft committee machine trained on teacher data, the asymptotic generalisation error grows linearly with the number of student units beyond the number of teacher units, to first order in the learning rate.
rigor: heuristic
provenance: published
source: "[[goldt2020dynamics]]"
locator: "Section 2, Eq. (11)"
models: ["[[Committee machine]]", "[[Teacher-student setup]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Teacher-student regression on Gaussian inputs]]", "[[Soft committee machine (definition)]]", "[[Squared loss]]", "[[One-pass SGD]]", "[[Large input dimension with a finite number of hidden units]]", "[[Infinite training time]]"]
quantity: "[[Teacher-student generalisation error]]"
review: draft
---

Let the teacher be a [[soft committee machine (definition)|soft committee machine]] with $M$ hidden units and the student one with $K_1 \ge M$ units, both with the sigmoidal activation $g(x) = \operatorname{erf}(x/\sqrt{2})$ and with second-layer weights fixed at one. The teacher labels standard Gaussian inputs with additive Gaussian noise of standard deviation $\sigma_0$, the student is trained by [[one-pass SGD]] on the [[squared loss]], and the input dimension grows with the widths fixed. In the limit of [[infinite training time]], the [[teacher-student generalisation error]] of the student, expanded to first order in the learning rate $\eta$ and in the noise variance, is

$$\varepsilon^\star = \frac{\sigma_0^2 \eta}{2\pi}\left(L_1 + \frac{M}{\sqrt{3}}\right) + O(\eta^2), \qquad L_1 = K_1 - M,$$

so that with all else equal it increases linearly with the number $L_1$ of superfluous student units.

```quote
This intuition is borne out by an expansion of $\epsilon_{g}^{*}$ in
the limit of small learning rate $\eta$, which yields

$$\epsilon_{g}^{*}=\frac{\sigma^{2}\eta}{2\pi}\left(L+\frac{M}{\sqrt{3}}\right)+\mathcal{O}(\eta^{2}),$$

(11)

which is indeed the sum of the error of $M$ independent hidden units that are
specialised to a single teacher hidden unit, and $L=K-M$ superfluous units
contributing each the error of a hidden unit that is “learning” from a hidden
unit with zero weights $w^{*}_{m}=0$ (see also Sec. D of the SM).
```

> [!notation]
> - $L_1$ — the number of superfluous hidden units of the student, $K_1 - M$. The source writes it `L`.
> - $\operatorname{erf}$ — the error function, the integral of the standard normal density.

## Derivation

The source perturbs the closed equations of motion for the order parameters to first order in the noise variance and solves the resulting fixed point to first order in the learning rate; the two terms of the formula are the error of the $M$ student units that specialise to the teacher and the error of the $L_1$ units that have no teacher unit to specialise to. It checks the formula against a single run of SGD in its Figure 2a.

## Remarks

- The source writes the standard deviation of the output noise as `σ`; this note uses $\sigma_0$, the symbol of the assumption that fixes the teacher and its noise. Its $\eta$ is the learning rate, and its `L` and `K` are the number of superfluous units and of student units.
- The derivation is not a proof: the fixed point is found by a perturbative expansion in the noise and in the learning rate, and the order parameters are read off the ODEs rather than bounded. The paper proves the ODE description itself in its Theorem 1.1, which is [[the learning dynamics of a finite-width student follow closed ODEs in the large input dimension]].
- The linear growth is not specific to one activation: it holds for sigmoidal students (Eq. (11)), for linear students in the small-learning-rate limit (Eq. (13)), and, as the paper reports experimentally, for ReLU students (Section 2). What changes with the activation is the behaviour when both layers are trained, where sigmoidal students improve with size (Section 3).
- The result is about the asymptotic error after convergence; it says nothing about the error at a finite number of examples, and the paper reports that with a small finite training set the smallest error can be at $K_1 > M$ (Section 2).
