---
type: result
summary: The test error of random features ridge regression has an exact limit when the number of features, the number of samples and the input dimension grow in proportion, and the limit shows double descent.
rigor: proved
kind: theorem
provenance: published
source: "[[mei2022generalization]]"
locator: "Theorem 2"
assumes: ["[[Inputs uniform on the sphere]]", "[[Proportional asymptotics]]"]
uses: ["[[Random features model (definition)]]"]
explains: ["[[Double descent]]"]
models: ["[[Random features model]]"]
frameworks: ["[[Random matrix theory]]"]
review: draft
---

Fit the [[Random features model (definition)|random features model]] with $N$ features by ridge regression with a fixed penalty $\lambda > 0$, on $n$ samples with [[inputs uniform on the sphere]] of radius $\sqrt{d}$. Draw the first-layer weights uniformly from the same sphere, and assume [[proportional asymptotics]] with $N/d \to \psi_1$ and $n/d \to \psi_2$. Let the labels be $y = f_\star(x) + \varepsilon$, where the noise $\varepsilon$ has mean zero, variance $\sigma^2$ and a finite fourth moment, and the target $f_\star$, which may change with $d$, is the sum of a constant, a linear function whose coefficient vector has squared norm tending to $F_1^2$, and a non-linear part that is a centred isotropic Gaussian process with variance tending to $F_\star^2$. Let the activation $\varphi$ be weakly differentiable, with $\varphi$ and its weak derivative bounded by an exponential.

Then the test error $R_{\mathrm{RF}}$, the mean squared error of the fitted model against $f_\star$ on a new input, satisfies

$$\mathbb{E} \left| R_{\mathrm{RF}} - \left[ F_1^2 \, \mathcal{B} + (\sigma^2 + F_\star^2) \, \mathcal{V} + F_\star^2 \right] \right| \to 0 ,$$

where the expectation is over the training inputs, the first-layer weights, the noise and the non-linear part of the target. The functions $\mathcal{B}$ and $\mathcal{V}$ are explicit: they depend only on $\psi_1$, $\psi_2$, the ratio $\mu_1 / \mu_\star$ and the rescaled penalty $\lambda / \mu_\star^2$, where $\mu_0 = \mathbb{E}[\varphi(G)]$, $\mu_1 = \mathbb{E}[G \varphi(G)]$ and $\mu_\star^2 = \mathbb{E}[\varphi(G)^2] - \mu_0^2 - \mu_1^2$ for a standard normal $G$, all three assumed non-zero. Their formulas are Definition 1 of the source.

> [!notation]
> - $F_1$ — the limit of the norm of the coefficient vector of the linear part of the target.
> - $F_\star$ — the limit of the standard deviation of the non-linear part of the target.
> - $\mu_0$, $\mu_1$, $\mu_\star$ — constants of the activation: its mean, the size of its linear part and the size of the rest, for a standard normal argument.
> - $G$ — a standard normal random variable.

## Proof

In the source, Section 8, with methods from random matrix theory.

## Remarks

- The penalty in the statement is the source's, which multiplies $\lVert a \rVert^2$ by $N\lambda/d$ for a model without the factor $1/\sqrt{N}$.
- The source writes the target as $f_d$, with the dimension as a subscript.
- The theorem needs $\lambda > 0$ fixed while the sizes grow. The curve without regularization is obtained by letting $\lambda \to 0$ afterwards, and the authors stress that this need not be the risk of the minimum-norm interpolant at finite size.
- For small $\lambda$ the limiting error has a peak at the interpolation threshold $N = n$, and for $\lambda \to 0$ it diverges there.
