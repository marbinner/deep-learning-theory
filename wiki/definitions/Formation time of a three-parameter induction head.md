---
type: definition
kind: quantity
summary: "The first time in training at which the three strengths of a minimal induction head, the previous-token step, the matching step and the readout, are all at least one half."
source: "[[musat2025emergence]]"
locator: "Definitions 2 and 3"
uses: ["[[Induction head]]"]
review: draft
---

In the model where [[Only the three parameters of the induction head are trained|only the three parameters of an induction head are trained]], the **formation time** of the head is

$$t_{\mathrm{ind}}=\inf\left\{t:\ \min\bigl(\alpha(t),\beta(t),\gamma(t)\bigr)\geq\tfrac12\right\}.$$

```quote
We say that in-context learning has emerged at the first time when the induction head is present.
```

> [!notation]
> - $\alpha$ — the strength of the previous-token step in the first layer.
> - $\beta$ — the strength of the matching step in the second layer.
> - $\gamma$ — the strength of the readout.
> - $t_{\mathrm{ind}}$ — the formation time of the head.

## Remarks

- The threshold $1/2$ is a convention. The definition reads the weights of the model, not its behaviour, so it applies only where the weights have this form.
- For language models [[aoyama2026predicting]] reads the time off the behaviour of the heads instead: [[Emergence point of induction heads]].
