---
type: assumption
axis: algorithm
summary: The recurrent networks of the Long Range Arena experiments are trained by the AdamW optimizer, with the learning-rate schedule and the smaller learning rate on the recurrent parameters the source states.
source: "[[orvieto2023resurrecting]]"
locator: "Section 2.2 and Appendix D.2"
implies: ["[[AdamW]]"]
review: draft
---

The networks of the Long Range Arena experiments are trained by the [[AdamW]] optimizer, with the learning rate warmed up linearly over the first ten per cent of training and annealed along a cosine curve thereafter, a smaller learning rate and no weight decay on the recurrent parameters, and hyperparameters tuned on a logarithmic grid.

```quote
All experiments are repeated three times, and we report the mean and standard error. Networks are trained using the AdamW optimizer (Loshchilov and Hutter, 2017). We use a smaller learning rate and no weight decay on the recurrent parameters, as suggested by Steil (2004); Gu et al. (2021a). We tune hyperparameters such as learning rates for all models on a logarithmic grid for best accuracy.
```

## Remarks

- The source gives the warm-up schedule in Appendix D.2: the learning rate rises linearly from $10^{-7}$ over the first $10$ per cent of training and then anneals along a cosine curve down to $10^{-7}$; the weight decay is applied to all parameters except the recurrent parameters `A` and `B` (and `\gamma` and `\Delta` where applicable). The condition is the pair of choices the part of the setup fixes: the optimizer and the schedule.
- The one-layer toy experiments of Section E.2 train with [[Adam]], not AdamW; the condition above is the optimizer of the Long Range Arena experiments the results of [[orvieto2023resurrecting]] report.