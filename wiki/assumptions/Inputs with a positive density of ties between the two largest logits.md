---
type: assumption
summary: "Over the data distribution, the gap between the two largest logits of a softmax, in units of their standard deviation, has a density that is continuous near zero and positive at zero."
axis: data
source: "[[liu2026emergent]]"
locator: "Appendix B.4, Assumption 2"
review: draft
---

Let $\Delta(x) \ge 0$ be the difference between the largest and the second largest logit of a softmax on the input $x$, divided by the standard deviation of the logits. Over the distribution of the inputs, $\Delta(x)$ has a density $\rho$ that is continuous near zero, and $\rho(0) > 0$.

```quote
The data distribution affects the probability density $\rho_{\Delta\epsilon_{i}}(\cdot)$ of gap $\Delta\epsilon_{i}$. Data are sufficiently complex and diverse such that $\rho_{\Delta\epsilon}$ is continuous near zero and $\rho_{\Delta\epsilon}(0)\neq 0$.
```

> [!notation]
> - $\Delta(x)$ — the gap between the two largest logits on the input $x$, in units of their standard deviation.
> - $\rho$ — the density of $\Delta(x)$ over the inputs.

## Remarks

- The condition says that some inputs lie arbitrarily close to a boundary between two classes. The source argues that it holds when the inputs of the softmax vary continuously (Appendix B.4).
- The source measures the density for the attention heads of Pythia and OLMo-2 models and finds it positive at zero for most of them (Figs. 12, 14 and 16).
