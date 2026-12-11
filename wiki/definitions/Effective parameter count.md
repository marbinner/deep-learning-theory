---
type: definition
kind: quantity
summary: The number of parameters that would give the same test loss as a model enlarged beyond the count that its data can support.
source: "[[muennighoff2023scaling]]"
locator: "Section 3.1, Eq. (6), and Appendix A, Eqs. (14) and (15)"
review: draft
---

**Effective parameter count** is the number of parameters that would give the same test loss as a model of $p$ parameters trained on $U$ unique tokens, when the parameters beyond the count that those tokens can support learn the same features over again. In the model of [[muennighoff2023scaling]] it is

$$p' = p_{\mathrm{sup}} + p_{\mathrm{sup}}\,\tau_p\left(1-\exp\left(-\frac{\max(p/p_{\mathrm{sup}} - 1,\, 0)}{\tau_p}\right)\right),$$

where $p_{\mathrm{opt}}$ is the parameter count that is compute-optimal for $U$ unique tokens, $p_{\mathrm{sup}} = \min(p_{\mathrm{opt}}, p)$ is the count that the data supports, and $p' = p$ when the model is no larger than that.

```quote
Just as processing repeated tokens yields a diminishing return, both intuitively and empirically, models with sizes that vastly outstrip the available data also offer diminishing returns per parameter. Hence we use a symmetric formula for the number of effective parameters, where again $R^{*}_{N}$ is learned, $$N^{\prime}=U_{N}+U_{N}R_{N}^{*}(1-e^{\frac{-R_{N}}{R_{N}^{*}}})\;$$
```

> [!notation]
> - $U$ — the number of unique training tokens: the size of the corpus.
> - $p_{\mathrm{opt}}$ — the number of parameters that is compute-optimal for $U$ unique tokens.
> - $p_{\mathrm{sup}}$ — the number of parameters that the data supports: the smaller of $p_{\mathrm{opt}}$ and $p$.
> - $\tau$ — a half-life: the number of repetitions at which the next repeat is worth $1/\mathrm{e}$ of a fresh one; the subscript names what is repeated, the data or the parameters.

## Remarks

- The source obtains $p_{\mathrm{opt}}$ from the compute-optimal allocation of [[hoffmann2022training]]: it sets the number of tokens there to $U$, reads off the parameter count that goes with it, and takes the smaller of that and $p$ as the supported count $p_{\mathrm{sup}}$ (Appendix A, Eq. (15)). For its fit on C4 that count is $0.051\,U$ (Appendix A, Eq. (17)).
- The source's argument for the form is the extreme case: a model trained on a single token gains nothing from parameters beyond the first few, so the value of an added parameter must fall to zero when the data does not grow (Appendix A).
- The source writes the number of parameter repetitions as `R_N`, the excess of $p$ over $p_{\mathrm{sup}}$ divided by $p_{\mathrm{sup}}$ and at least zero, the supported count as `U_N`, and the effective parameters as `N'`. It fits a half-life of $5.3$ repetitions, so that the sixth repeat of the optimal parameter count is worth about $1/\mathrm{e}$ of a fresh parameter.
- The formula is the same as [[Effective data size]] with parameters in place of tokens, which is why the source calls the two terms symmetric.
