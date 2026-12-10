---
type: assumption
summary: The prompt has non-zero probability under the pretraining distribution given the prompt concept, which the source assumes where it begins its analysis.
axis: target
source: "[[xie2022explanation]]"
locator: "Section 3.1"
review: draft
---

The prompt has non-zero probability under the pretraining distribution given the prompt concept $c^\star$: the prompt — the training examples followed by the test input $x_{\mathrm{test}}$ — has positive probability under $c^\star$.

The source assumes this where it begins its analysis, in Section 3.1, and its regularity assumptions (Assumption 5 of its Section 2.1) mainly ensure that the prompt is not zero probability under $c^\star$.

> [!notation]
> - $c^\star$ — the prompt concept: the concept from which the examples of the prompt are generated.
> - $x_{\mathrm{test}}$ — the test input of a prompt: the input whose output is to be predicted.

```quote
In the following, assume that the prompt has non-zero probability under the pretraining distribution $p$ given ${\theta^{*}}$, meaning that $p(S_{n},x_{\text{test}}|{\theta^{*}})>0$.
```

## Remarks

- The source writes the prompt as `S_n` and the prompt concept as `θ*`; this wiki writes the concept $c^\star$.
- The hypothesis is what makes the posterior over concepts well defined: if the prompt had zero probability under $c^\star$, Bayesian inference could not infer the prompt concept.
- The condition is not one of the source's numbered assumptions; it is the hypothesis the source states at the start of Section 3.1, and its proof of Theorem 1 uses it.
