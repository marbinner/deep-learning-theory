---
type: definition
kind: quantity
summary: The number of additional real training samples an augmented model would need to match an unaugmented reference model.
source: "[[geiping2023much]]"
locator: "Equation (1)"
review: draft
---

Let $n_{\mathrm{base}}$ be the number of base training samples, let $f_{\mathrm{aug}}$ be the validation accuracy of a model trained with an augmentation policy, and let $f_{\mathrm{ref}}$ be the accuracy-versus-sample-size curve of an un-augmented reference model. The **exchange rate** of the augmentation at base size $n_{\mathrm{base}}$ is

$$v(n_{\mathrm{base}})=f_{\mathrm{ref}}^{-1}(f_{\mathrm{aug}}(n_{\mathrm{base}}))-n_{\mathrm{base}}.$$

It is the additional number of real samples that the reference model would need to reach the augmented model's accuracy.

```quote
For an augmentation policy described by $f_{\text{aug}}=ax^{-c}+b$, we define its exchange rate via [...] for a base dataset size $x$. We visualize this quantity in Figure 1 (right). This metric measures exactly the gain in accuracy between the un-augmented and augmented power laws shown on the left-hand side and converts this quantity into additional samples by evaluating on how much more data the reference models would need to realize the same accuracy as the augmented model.
```

> [!notation]
> - $n_{\mathrm{base}}$ — the number of base training samples.
> - $f_{\mathrm{aug}}$ — validation accuracy as a function of base-sample count for a model trained with augmentation.
> - $f_{\mathrm{ref}}$ — validation accuracy as a function of base-sample count for an un-augmented reference model.
> - $v(n_{\mathrm{base}})$ — the exchange rate: extra real samples worth the same accuracy gain.
> - $\mathrm{coef}$ — the prefactor of the fitted power law.
> - $\mathrm{exp}$ — the exponent of the fitted power law.
> - $\mathrm{limit}$ — the asymptotic accuracy level of the fitted power law.

## Remarks

- The source estimates the curves by fitting power laws $f(n_{\mathrm{base}})=\mathrm{coef}\,n_{\mathrm{base}}^{-\mathrm{exp}}+\mathrm{limit}$ to measured validation accuracies.
- The exchange rate is empirical and depends on the reference model, augmentation policy, base-sample range and evaluation distribution.
- It is not a theorem about an equivalent data size; it translates an accuracy gap into a sample-size gap along a fitted reference curve.