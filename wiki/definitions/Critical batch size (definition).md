---
type: definition
kind: quantity
aliases: [CBS, critical batch]
summary: "The batch size at which the examples-steps tradeoff turns: at it, reaching the target loss costs twice the fewest examples and twice the fewest steps, and beyond it a larger batch buys almost nothing."
source: "[[mccandlish2018empirical]]"
locator: "Section 2.3, Eq. (2.12)"
review: draft
---

Fix a target loss and train one model to it at every batch size $B$, recording the number of examples $D(B)$ processed and the number of optimization steps $S(B)$ taken. The **critical batch size** is the batch size at which the tradeoff between examples and steps turns: below it, doubling the batch roughly halves the steps needed for the same progress; above it, a larger batch needs markedly more examples for only a marginal reduction of the steps. The definition of [[mccandlish2018empirical]] fits the pairs $\langle D, S \rangle$ to

$$S/S_{\min} - 1 = (D/D_{\min} - 1)^{-1},$$

with $D_{\min}$ the fewest examples that can reach the loss and $S_{\min}$ the fewest steps, and takes

$$B_{\mathrm{crit}} = \frac{D_{\min}}{S_{\min}},$$

the ratio of the two fitted minima. At $B = B_{\mathrm{crit}}$ reaching the loss costs twice $D_{\min}$ examples and twice $S_{\min}$ steps, which the source calls the natural compromise between time and compute; the source writes it $\mathcal{B}_{\mathrm{crit}}$ (Equation 2.12).

> [!notation]
> - $B_{\mathrm{crit}}$ — the critical batch size at a target loss: $D_{\min}/S_{\min}$ from the fit of the examples-steps tradeoff.
> - $D_{\min}$ — the fewest examples that reach the target loss, achieved at the optimal batch size; the wiki reserves $n$ for the number of training examples.
> - $S_{\min}$ — the fewest optimization steps that reach the target loss, achieved as the batch size grows without bound.
> - $D(B)$ — the number of examples processed to reach the target loss at batch size $B$; $S(B)$ the number of steps taken at that batch size.
> - $E_{\min}$ — the fewest training examples processed to reach the target loss, in the interpretation of [[zhang2024does]] (Appendix E); $S_{\min}$ there the fewest steps.

```quote
From this relation we can identify a critical value of the batch size when training to a given value of the loss

$$\mathcal{B}_{{\rm crit}}({\rm Loss})=\frac{\text{Min Examples}}{\text{Min Steps}}$$

Training at this critical batch size provides a natural compromise between time and compute, as we take only twice the minimum number of optimization steps and use only twice the minimum amount of data. The critical batch size represents a turning point, so that for $B>{\cal B}_{\rm crit}$ there are diminishing returns from greater data parallelism.
```

## Remarks

- The definition is local to a target loss: the source notes that both the noise scale and the critical batch size grow over a training run, so the critical batch size depends on the level of performance to which the model is trained (Sections 2.3 and 3.1).
- Other sources measure it at a different overhead. [[zhang2024does]] define the critical batch size as the largest batch size at which the number of steps to a target loss is at most 20% above the linear extrapolation from the optimal batch size (Definition 1), and [[bergsma2025power]] fit the same hyperbolic tradeoff and take the ratio of the fitted minima (Definition 3.1), as here. [[zhang2024does]] notes that its definition has a similar interpretation to $\frac{E_{\min}}{S_{\min}}$ of McCandlish et al. (2018), where $E_{\min}$ is the fewest training examples processed to reach the target loss and $S_{\min}$ the fewest steps (Appendix E), and [[bergsma2025power]] converts one into the other by a factor of 5 (Appendix D.3); the fitted exponents of the two sources on transformer runs are close ($0.47$ and $0.462$), which [[bergsma2025power]] read as evidence that both works independently measure the same fundamental scaling behavior (Section 3.3).
- The critical batch size is not the [[Gradient noise scale|gradient noise scale]]. The full noise scale is computed from the gradient, its covariance and the Hessian at a point, and the simplified form, which drops the Hessian, predicts the critical batch size at the order-of-magnitude level on the tasks the source measures ([[mccandlish2018empirical]], Section 3); [[merrill2025critical]] measure it directly on OLMo 1B and 7B and find the noise scale underestimates it by several orders of magnitude.