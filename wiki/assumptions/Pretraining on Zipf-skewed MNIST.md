---
type: assumption
summary: "The toy classifier is initialized from a neural network pretrained on labeled MNIST data whose class frequencies follow Zipf's law."
axis: initialization
source: "[[nguyen2026primacy]]"
locator: "Section 4.1"
review: draft
---

The classifier used in the controlled toy experiment is a neural network pretrained on labeled MNIST images whose class frequencies follow Zipf's law with skewness parameter $\beta$; RLVR fine-tuning then starts from that pretrained network. A comparison starts the same kind of network from random initialization. The condition fixes the pretrained initialization; it does not fix the architecture, the reward or the update rule.

```quote
In this section, we study the impact of primacy bias in RLVR in a toy image classification setting where we can control the full pre-training and post-training pipeline, as well as input difficulty. Using a standard image classification task like MNIST [21], we first pre-train a neural network on a labeled dataset and then fine-tune it with GRPO [33], where the reward is 1 if the predicted class matches the ground-truth label and 0 otherwise.
In this setting, we control the input’s difficulty based on how often its class appears in the pre-training dataset. We model this effect using Zipf’s law distribution.
```

> [!notation]
> - $\beta$ — the skewness parameter of the Zipf distribution of pretraining class frequencies.

## Remarks

- This is a pretrained image classifier, not a language model pretrained on natural language; the note records the initialization used in the source's toy experiment in Section 4.1.
