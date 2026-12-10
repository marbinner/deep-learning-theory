---
type: result
summary: A two-layer student trained by online SGD that only trains its first layer has an asymptotic generalisation error that grows linearly in the number of superfluous hidden units, in the small-noise limit.
rigor: heuristic
provenance: published
source: "[[goldt2020dynamics]]"
locator: "Equations (11) and (14), Section 2"
models: ["[[Two-layer network]]"]
assumes: ["[[Teacher-student regression on Gaussian inputs]]", "[[One-pass SGD]]", "[[Isotropic Gaussian covariates]]", "[[Squared loss]]"]
independent-of: [initialization]
about: ["[[Statistical mechanics of learning]]"]
review: draft
---

Let the labels come from a two-layer teacher on standard Gaussian inputs, as in [[Teacher-student regression on Gaussian inputs]], and let the student train by [[One-pass SGD|one-pass SGD]] with only its first layer trainable, its second-layer weights fixed at one (a soft committee machine). Write $\varepsilon_g^\star$ for the asymptotic generalisation error — the mean squared difference between the teacher's and the student's output, averaged over the inputs — at the end of training. Then for a student with $K_1$ hidden units against a teacher with $M$ hidden units, at small learning rate and small output noise, the error grows linearly in the number of superfluous units $K_1 - M$:

$$\varepsilon_g^\star = \frac{\sigma^2 \eta}{2\pi}\left(K_1 - M + \frac{M}{\sqrt{3}}\right) + O(\eta^2),$$

and the same scaling holds for linear and (by experiment) ReLU activations. The $K_1 - M$ superfluous units carry no information about the teacher but pick up fluctuations of the output noise, and each contributes an error of one hidden unit.

```quote
In the over-parameterised case, $L=K-M$ student nodes are effectively trying to specialise to teacher nodes which do not exist, or equivalently, have weights zero. These $L$ student nodes do not carry any information about the teachers output, but they pick up fluctuations from output noise and thus increase $\epsilon_{g}^{*}$. This intuition is borne out by an expansion of $\epsilon_{g}^{*}$ in the limit of small learning rate $\eta$, which yields $$\epsilon_{g}^{*}=\frac{\sigma^{2}\eta}{2\pi}\left(L+\frac{M}{\sqrt{3}}\right)+\mathcal{O}(\eta^{2}),$$ [...] which is indeed the sum of the error of $M$ independent hidden units that are specialised to a single teacher hidden unit, and $L=K-M$ superfluous units contributing each the error of a hidden unit that is “learning” from a hidden unit with zero weights $w^{*}_{m}=0$
```

> [!notation]
> - $\varepsilon_g^\star$ — the asymptotic generalisation error at the end of training; the source writes it as `\epsilon_{g}^{*}`.

## Remarks

- The result is a perturbative expansion, not a theorem: the asymptotic error is obtained by perturbing the ODEs of [[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]] to first order in the noise, and the closed form for the coefficient holds to first order in the noise variance (and, in the expansion above, in the learning rate); the paper checks it against single runs of SGD and reports agreement.
- The scaling is found by numerical integration of the ODEs when the expansion is not available: for linear networks the full first-order-in-noise formula is Eq. (12) of the source, and for ReLU the paper reports the same scaling from experiments (Figure S3).
- Weight decay did not improve the error of a student with superfluous units in the paper's experiments (Section 2, Discussion), and lowering the learning rate only trades the error against the training time (Figure S2).
- The source's symbols: `K` for the student width and `L` for the superfluous count; this note uses $K_1$ as in [[Teacher-student regression on Gaussian inputs]] and writes the superfluous count as $K_1 - M$, because the wiki reserves $m$ (as the width) and $L$ (as the depth).