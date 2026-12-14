---
type: definition
kind: property
summary: A reduction of the effective data transferred by pretraining in the high-data regime, so that pretraining costs in-domain data instead of saving it.
source: "[[hernandez2021scaling]]"
locator: "Section 3.1"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

**Ossification** is the reduction of the [[Effective data transferred|effective data transferred]] by pretraining that the paper observes for its smallest models in the high-data regime: for a 1M-parameter model the paper gets better performance training from scratch on datasets larger than $10^{8}$ characters, so that there pretraining costs in-domain data instead of saving it. The name suggests that pretraining fixes the weights so that they adapt less well to the fine-tuning distribution.

```quote
Can pre-training ever hurt the performance of a fine-tuned model? We refer to this phenomenon as ‘ossification,’ to suggest that pre-training can ossify the model weights so that they don’t adapt as well to the fine-tuning distribution in the high data regime..
```

## Remarks

- The paper observes ossification for its smallest fine-tuned models in the high-data regime, and says that it is entirely possible that large models would behave differently there (Section 3.1).
- The paper describes pretraining in this regime as a particularly bad initialization that the model has trouble recovering from, and says that sufficient tuning might recover from it, which it did not investigate (Section 3.1).
- The paper does not state the sign of the effective data transferred in this regime: it reports that pre-training reduces the effective data and that its small fine-tuned models did not reach from-scratch performance. Read against the low-data law, which gives a positive effective data transferred, the effect the paper reports in the high-data regime goes the other way; the paper states no sign.
