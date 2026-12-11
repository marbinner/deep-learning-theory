---
type: assumption
summary: The out-of-distribution inputs have directions outside the span of the training inputs, at least as many as the number of features.
axis: data
source: "[[kumar2022fine]]"
locator: "Section 3.1"
review: draft
---

The out-of-distribution inputs have second moment $\Sigma = \mathbb{E}[xx^\top]$, and its range contains more than $\kappa$ directions outside the row space $\mathcal{S}$ of the training inputs.

```quote
We assume that the OOD data contains examples outside the span of the training data. Formally, let $P_{\mathsf{ood}}$ have second moment $\Sigma=\mathop{\mathbb{E}}[xx^{\top}]$ where $x\sim P_{\mathsf{ood}}$, and we assume $\Sigma$ is invertible. [...] We don’t need $\Sigma$ to be invertible, but just require the OOD span $T=\mbox{Range}(\Sigma)$ to have some directions outside the training span: $\dim(T\setminus S)>k$.
```

> [!notation]
> - $\mathcal{S}$ — the row space of the training inputs.
> - $\kappa$ — the number of pretrained features.

## Remarks

- The source writes the out-of-distribution second moment as `\Sigma`, the span of the training inputs as `S` and the out-of-distribution span as `T`. This note writes the training span as $\mathcal{S}$.
- This is the "large OOD shift" of the source: the test distribution has directions that no training example spans, so a predictor fitted only on the training span has to extrapolate.