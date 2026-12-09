---
type: result
summary: When a part of the signal lies in unobserved features and the observed features carry more of it as they are added, the risk of minimum-norm least squares can attain its global minimum beyond the interpolation threshold.
rigor: heuristic
provenance: published
source: "[[hastie2022surprises]]"
locator: "Section 5.3, Eq. (23) and its item 4"
assumes: ["[[Misspecified linear model with unobserved features]]", "[[Isotropic features with independent entries]]", "[[Linear regression (definition)]]", "[[Minimum-norm least squares estimator]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
uses: ["[[Signal captured by the observed features]]", "[[Risk of minimum-norm least squares in a misspecified isotropic model]]", "[[Out-of-sample prediction risk]]"]
models: ["[[Linear regression]]"]
review: draft
---

Assume the misspecified model of [[Risk of minimum-norm least squares in a misspecified isotropic model]], with its [[isotropic features with independent entries]], its [[proportional asymptotics]], and its label noise of variance $\sigma^2$. Let $r$ denote the total signal strength and let the [[signal captured by the observed features]] fall as features are added according to [[Signal captured by the observed features grows with the model size]], with decay exponent $s$. Then the limiting [[out-of-sample prediction risk]] $R_s(\gamma)$ of the [[minimum-norm least squares estimator]] is the two-branch formula of that theorem with the captured fraction given by that assumption, and:

- on $(1,\infty)$ the risk is monotonically decreasing and worse than the null risk $r^2$ when $\mathrm{SNR} \le 1$, and it approaches the null risk from above as $\gamma \to \infty$;
- when $\mathrm{SNR} > 1$ and $s$ is small enough, the global minimum of $R_s(\gamma)$ is at some $\gamma > 1$. A sufficient but not necessary condition is $s \le 1 + 1/\mathrm{SNR}$.

```quote
Since adding features should generally improve our approximation capacity, it is reasonable to model $\kappa=\kappa(\gamma)$ as an increasing function of $\gamma$. [...] For small enough $a>0$, the global minimum of the min-norm least squares risk $R_{a}(\gamma)$ occurs after $\gamma=1$. A sufficient but not necessary condition is $a\leq 1+\frac{1}{\mathrm{SNR}}$ [...]

[...] on $(1,\frac{\mathrm{SNR}}{\mathrm{SNR}-1})$, the min-norm least squares risk $R_{a}(\gamma)$ is always worse than the null risk (regardless of $a>0$), and it is monotonically decreasing.
```

> [!notation]
> - $r$ — the total signal strength: the norm of the whole coefficient vector.
> - $\mathrm{SNR}$ — the signal-to-noise ratio in the misspecified model, the squared total signal strength divided by the label-noise variance.

## Derivation

Not a theorem but the reading of a formula. Substituting the polynomial form of [[Signal captured by the observed features grows with the model size]] into the risk of [[Risk of minimum-norm least squares in a misspecified isotropic model]] gives the two branches of Eq. (23) of the source. The source lists the properties of those branches stated above as items 2 to 4 of Section 5.3, without a separate proof.

## Remarks

- The claim is about where the limiting risk is smallest, not about the risk being small: the source says in its item 3 that on $(1,\frac{\mathrm{SNR}}{\mathrm{SNR}-1})$ the risk is worse than the null risk for every positive decay exponent.
- $\kappa$ is a function of $\gamma$ here, which is an assumption about how the observed features are chosen as the model grows, and not a property that the source proves. It is the assumption that a feature generator is designed to capture more of the target as it is made larger.
- The source's Section 5.3 states the same items for the well-specified isotropic case, in which the global minimum of the risk is at $\gamma = 0$; the item above is the one that concerns $\gamma > 1$.
- The source writes `q` for the dimension of the unobserved feature space and `\theta` for its coefficients, as in [[Signal captured by the observed features]]; its `a` corresponds to $s$ here.
