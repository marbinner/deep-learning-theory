---
type: result
summary: A probability metric cannot fall far below zero when the corrupted run puts near-zero probability on the correct token, so it misses components that hurt the behaviour, such as a negative name-mover head in GPT-2 small.
rigor: empirical
provenance: published
source: "[[zhang2024best]]"
locator: "Section 4.2, Circuit discovery with probability"
assumes: ["[[Indirect object identification task]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
quantity: ["[[Indirect effect of a mediator]]"]
about: ["[[Activation patching]]"]
architectures: ["[[Transformers]]"]
review: draft
---

The patching effect measured by the probability of the correct token is bounded below by the negative of the probability that the corrupted run gives it, because the patched probability cannot be negative. When the corrupted run already puts near-zero probability on the correct token, a component that lowers the model's performance has almost no room to show a negative effect, and probability cannot detect it. On [[indirect object identification task|indirect object identification]] in GPT-2 small, with the second occurrence of the subject replaced by the indirect object, the corrupted run gives the correct name a probability of 0.03. The negative name-mover head 11.10 then lies within two standard deviations of the mean patching effect under probability and is missed, while logit difference and KL divergence detect it.

```quote
In the corrupted run of STR, the average probability of outputting the original IO is $0.03$. Hence, the patching effect in probability, $\mathbb{P}_{\text{pt}}(\text{IO})-\mathbb{P}_{*}(\text{IO})$, is at least $-0.03$, as $\mathbb{P}_{\text{pt}}(\text{IO})$ is non-negative. [...] In general, probability must fail to detect negative model components, if corruption reduces the correct token probability to near zero. We now give a cleaner experimental demonstration of this concern, using an original approach of Wang et al. (2023).
```

## Method

The experiment patches the output of each attention head of GPT-2 small, one head at a time, on 500 indirect object identification sentences. The clean prompts are sampled from the distribution of the task, and the corrupted prompt is made by replacing the second occurrence of the subject by the indirect object, which keeps the prompt in distribution. A head is detected when its patching effect is two standard deviations from the mean effect over the heads, and the effects are measured by probability, logit difference and KL divergence. The negative name-mover heads are 10.7 and 11.10, which the paper's Table 5 lists as detected under logit difference and KL divergence.

## Remarks

The argument is about a metric, not about a model: any metric that is bounded below by zero on the corrupted run has the same difficulty. The paper says that the effect under probability is at least $-0.03$ because the patched probability is non-negative, and that detecting the head would need the patched probability to be near zero. Under Gaussian noising the corrupted run gives the correct name a probability of 0.13, which leaves more room, so the head is detected there. The paper recommends logit difference, which measures the difference between the logits of the correct and the incorrect name and so does not have the same floor.
