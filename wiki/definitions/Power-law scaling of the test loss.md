---
type: definition
kind: property
summary: The test loss obeys a power law in a size when it falls as a constant times a negative power of that size, and the exponent is called the scaling exponent.
source: "[[henighan2020scaling]]"
locator: "Eq. (1.1)"
review: draft
---

The test loss $R$ obeys a **power law** in a size $\nu$ if there are constants $c > 0$ and $\alpha > 0$ such that

$$R(\nu) = c\, \nu^{-\alpha}$$

over a range of $\nu$. The constant $\alpha$ is the **scaling exponent**: on logarithmic axes the line that the loss follows against $\nu$ has slope $-\alpha$. This reading of the exponent as a log–log slope is this note's own; the source states the form of the law and says that small deviations are visually amplified on a log-plot, but does not describe how to read the exponent off a plot. When the loss tends to a non-zero limit, the power law is written with an **irreducible** term,

$$R(\nu) = R_\infty + c\, \nu^{-\alpha},$$

where $R_\infty$ is the part of the loss that scaling does not remove.

```quote
By studying many different model sizes $N$, compute budgets $C$, or dataset sizes $D$, we demonstrate that the scaling relation for the loss

$\displaystyle L(x)=L_{\infty}+\left(\frac{x_{0}}{x}\right)^{\alpha_{x}}$

(1.1)

applies to each data modality, where $\alpha_{x}$ is a modality-dependent scaling exponent, and we primarily study $x=N,C,$ and occasionally $D$. We will refer to $L_{\infty}$ as the irreducible loss and the power-law scaling term as the reducible loss.
```

> [!notation]
> - $\nu$ — the size that is scaled: the number of parameters, the size of the training set, or the training compute.
> - $c$ — the constant prefactor of the power law.
> - $\alpha$ — the scaling exponent: the loss falls as $\nu^{-\alpha}$.
> - $R_\infty$ — the irreducible loss, the limit of $R(\nu)$ as $\nu \to \infty$.

## Remarks

- [[hestness2017deep]] write the same law as `ε(T_i) = α |T_i|^β_g` with a negative exponent, where `T_i` is the number of training samples and `ε` is the validation error. In this wiki's notation the exponent is $\alpha$, positive, and the size is $n$.
- The power law is a description of a range, not of a limit: $R(\nu) = c\,\nu^{-\alpha}$ cannot hold as $\nu \to \infty$ when $R_\infty > 0$; [[henighan2020scaling]] fit the two-term form $R(\nu) = R_\infty + c\,\nu^{-\alpha}$ (Eq. (1.1)).
- A power law in $\nu$ is a straight line on a log–log plot with slope $-\alpha$, so the exponent is the magnitude of the slope. [[hestness2017deep]] report that a change of architecture that lowers the whole curve without changing its slope leaves the exponent unchanged: "model improvements only shift the error but do not appear to affect the power-law exponent".
