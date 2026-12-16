---
type: assumption
summary: The target and source inputs have the same distribution, while the target label is a fixed scalar multiple of the source label.
axis: [data, target]
source: "[[lee2022surgical]]"
locator: "Section 3.1, Label perturbation"
review: draft
---

The source and target inputs are the same, $x_{\mathrm{trg}} = x_{\mathrm{src}}$, while the target label is a scalar multiple of the source label, $y_{\mathrm{trg}} = \tau y_{\mathrm{src}}$, for a scalar $\tau$. The source and target data are drawn from distributions $P_{\mathrm{src}}$ and $P_{\mathrm{trg}}$.

> [!notation]
> - $x_{\mathrm{src}}$, $x_{\mathrm{trg}}$ — the source and target inputs.
> - $y_{\mathrm{src}}$, $y_{\mathrm{trg}}$ — the source and target labels.
> - $\tau$ — the scalar by which the target label scales the source label.
> - $P_{\mathrm{src}}$, $P_{\mathrm{trg}}$ — the source and target data distributions.

```quote
Now suppose that the source and target inputs are the same $x_{\mathsf{trg}}=x_{\mathsf{src}}$, but the target output is perturbed from the source output: $y_{\mathsf{trg}}=ty_{\mathsf{src}}$ for some $t$.
```

## Remarks

- The source writes the label multiplier as `t`; this note writes it as $\tau$, because $t$ is the wiki's training time.
- This condition changes the labels, so it is a label shift rather than the label-preserving input shift of the open problem.
- This condition is used in [[Last-layer tuning can fit a scaled label that first-layer tuning cannot]].
