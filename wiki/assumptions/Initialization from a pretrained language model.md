---
type: assumption
summary: The model starts from the weights of a language model pretrained on natural language; the paper does not say which parts of the model are new.
axis: initialization
source: "[[hernandez2021scaling]]"
locator: "Section 2 and Section 3.1"
review: draft
---

The model starts from the weights of a language model pretrained on a corpus of natural language. The paper reports only that all of its models use a vocabulary of 50257 tokens, and it does not say which parts of the model are new. The condition fixes the initialization only; the objective, the optimizer and the data are separate parts of the setup.

```quote
The models pre-trained on language, fine-tuned on code, and trained on code from-scratch were all trained to convergence to the optimal early stopping point, with learning rates and optimization parameters similar to those from [KMH+20]. [...] We refer to this phenomenon as ossification because one could think of the pre-training as a particularly bad initialization that the model has trouble recovering from.
```

## Remarks

- The source's phrase is about the high-data regime, where pretraining acts as a bad initialization; the condition states the general fact that pretraining provides the initialization, which holds in both regimes.
- The source uses one vocabulary of 50257 tokens for all of its models (Section 2); it does not report which parameters, if any, are new in fine-tuning.
- A model trained from scratch meets no such condition: its initialization is not reported, and the results that compare the two name this condition for the pretrained side only.
