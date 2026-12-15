---
type: definition
kind: quantity
summary: The parameter count that a model trained in a given bit precision behaves like, the parameter count times a factor that saturates in the precision of each of its parts.
source: "[[kumar2024scaling]]"
locator: "Section 4.1, Eq. (3); Section 4.2, Eq. (4)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

**Precision-effective parameter count** is the number of parameters that a model behaves like when its weights, activations and key-value cache are held to a number of bits below the usual 16 or 32. For a model of $p$ parameters whose weights, activations and key-value cache are trained at $P_{\mathrm{w}}$, $P_{\mathrm{a}}$ and $P_{\mathrm{kv}}$ bits, it is

$$p_{\mathrm{eff}}(p, P_{\mathrm{w}}, P_{\mathrm{a}}, P_{\mathrm{kv}}) = p \left(1 - \exp\left(-\frac{P_{\mathrm{w}}}{\gamma_{\mathrm{w}}}\right)\right)\left(1 - \exp\left(-\frac{P_{\mathrm{a}}}{\gamma_{\mathrm{a}}}\right)\right)\left(1 - \exp\left(-\frac{P_{\mathrm{kv}}}{\gamma_{\mathrm{kv}}}\right)\right),$$

where $\gamma_{\mathrm{w}}$, $\gamma_{\mathrm{a}}$ and $\gamma_{\mathrm{kv}}$ are fitted positive constants that measure how sensitive each part of the model is to its precision. The factor of a part rises from zero towards one as its precision grows, so that at high precision the count is the parameter count itself, and when only the weights are quantized it is $p (1 - \exp(-P_{\mathrm{w}}/\gamma_{\mathrm{w}}))$. The count is the one quantity through which the source lets the precision of the parts of a model enter its loss: in the fitted law, two models trained on the same number of tokens have the same loss when they have the same count, whatever the precision and the parameter count that produce it.

```quote
In line with the empirical trends in Figure 3, we find the best fit for the tradeoff between weight precision and parameters is $N_{\text{eff}}(N,P_{\text{w}})=N(1-e^{-P_{\text{w}}/\gamma_{\text{w}}})$, where $\gamma_{\text{w}}$ is a fitted constant measuring the sensitivity of model weights (alternative fits explored in Appendix K). We therefore modify Chinchilla scaling to account for $N_{\text{eff}}$ by making the substitution $N\mapsto N_{\text{eff}}(N,P_{\text{w}})$, giving the modified form: [...] If the effects of quantizing weights, activations, and attention are independent, then a factorized, multiplicative interaction of the following form is a natural proposal. $$N_{\text{eff}}(P)=N(1-e^{-P_{\text{w}}/\gamma_{\text{w}}})(1-e^{-P_{\text{a}}/\gamma_{\text{a}}})(1-e^{-P_{\text{kv}}/\gamma_{\text{kv}}})$$
```

> [!notation]
> - $P_{\mathrm{w}}$ — the bit precision of the weights during training.
> - $P_{\mathrm{a}}$ — the bit precision of the activations during training.
> - $P_{\mathrm{kv}}$ — the bit precision of the key-value cache during training.
> - $p_{\mathrm{eff}}$ — the precision-effective parameter count.
> - $\gamma_{\mathrm{w}}$, $\gamma_{\mathrm{a}}$, $\gamma_{\mathrm{kv}}$ — fitted constants: how sensitive the weights, the activations and the key-value cache are to their precision.

## Remarks

- The source writes the count as `N_eff`, the parameter count as `N`, and the three precisions as `P_w`, `P_a` and `P_kv`; this note writes them $p_{\mathrm{eff}}$, $p$, $P_{\mathrm{w}}$, $P_{\mathrm{a}}$ and $P_{\mathrm{kv}}$.
- This is not the [[Effective parameter count]], which counts the parameters that repeated data makes redundant; both are the parameter count that a model behaves like, in a different respect, and neither is the other's special case.
- The factor is fitted as a saturating exponential, and the source tries other forms: a power law in the precision alone makes the fitted prefactors of the loss blow up, and an effective data size added to the parameter count fits slightly better with one more constant (Appendix C, Table 1).
- The three factors are fitted on runs with only one part in low precision, and the product fits the runs with several parts in low precision about as well as constants fitted on all of them together (Section 4.2, Figure 5).
- The source says that a different factorization, such as one layer by layer, may fit equally well, and that the product is its choice for the parts that low-precision training needs (Appendix M).
