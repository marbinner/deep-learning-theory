---
type: definition
kind: quantity
summary: The factor by which pretraining multiplies the fine-tuning set, the ratio of total effective data to fine-tuning data.
source: "[[hernandez2021scaling]]"
locator: "Eq. (1.2)"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **effective data multiplier** of pretraining is the factor by which pretraining multiplies the fine-tuning set, that is, the ratio $D_{\mathrm{tot}}/D_{\mathrm{F}}$ of the [[Effective data transferred|total effective data]] to the fine-tuning data. In the low-data regime, where the effective data transferred is much greater than the fine-tuning set, it is approximately $D_{\mathrm{T}}/D_{\mathrm{F}}$, so the multiplier falls as the fine-tuning set grows. A multiplier of $1000$ says that pretraining was worth a thousand times as much in-domain data as the model was fine-tuned on, as in the paper's example of a 40M-parameter model fine-tuned on 3e5 characters of Python (Figure 1).

```quote
In the low data regime the effective data from transfer is much greater than the amount of data fine-tuned on, $D_{T}>>D_{F}$. As a result, the total effective data, $D_{E}=D_{F}+D_{T}\approx D_{T}$, We find the multiplier formulation helpful in building intuition. Note that the multiplier goes down as $D_{F}$ increases. $$\textrm{effective data multiplier}=\frac{D_{F}+D_{T}}{D_{F}}\approx\frac{D_{T}}{D_{F}}=\frac{k(N)^{\beta}}{(D_{F})^{1-\alpha}}$$
```

## Remarks

- The multiplier is the form in which the paper says the transfer law is useful as intuition: pretraining effectively multiplies the fine-tuning dataset in the low-data regime, and the multiplier goes down as the fine-tuning dataset grows.
