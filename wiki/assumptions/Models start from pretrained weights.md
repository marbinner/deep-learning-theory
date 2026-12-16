---
type: assumption
summary: The ResNet-50 and BERT models in the group DRO experiments start from pretrained weights and are fine-tuned on the benchmark.
axis: initialization
source: "[[sagawa2020distributionally]]"
locator: "Appendix C.2"
review: draft
---

The image models are ResNet-50 networks from the PyTorch torchvision implementation, and the language model is `bert-base-uncased` from Hugging Face; each starts from pretrained weights and is fine-tuned on its benchmark.

```quote
We use the Pytorch torchvision implementation of the ResNet50 model,
starting from pretrained weights.
[...]
We use the Hugging Face pytorch-transformers implementation of the BERT bert-base-uncased model,
starting from pretrained weights (Devlin et al., 2019).
```

## Remarks

- The source reports the pretrained start separately for the two model families in Appendix C.2. The condition is on the `initialization` part of the setup; the architectures themselves are [[ResNet-50]] and [[BERT]].
- The source also specifies the fine-tuning optimizers and schedules in Appendix C.2: SGD with momentum $0.9$ and batch size $128$ for ResNet-50 with no data augmentation, and AdamW with dropout for BERT. Those details are part of the empirical statement's method, not this initialization condition.
