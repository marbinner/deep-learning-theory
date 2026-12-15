---
type: assumption
aliases: [No weight decay, Without weight regularization]
summary: Training adds no penalty on the parameters to the objective — there is no weight decay or weight regularization.
axis: objective
source: "[[hestness2017deep]]"
locator: "Sections 3, 4.3 and 4.4"
review: draft
---

No penalty on the parameters is added to the training objective: training uses no weight decay or weight regularization.

```quote
we control our experiments by removing regularization schemes that might reduce the model’s effective capacity (e.g., weight decay).
```

## Remarks

- The source states this for its experiments in [[hestness2017deep]]: it removes regularization schemes such as weight decay (Section 3), removes weight regularization for the ResNets (Section 4.3), and removes weight decay and noise for the speech models (Section 4.4).
