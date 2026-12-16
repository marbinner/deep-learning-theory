---
type: assumption
summary: Each task starts from an ImageNet-pretrained ResNet-50, a ResNet-26 trained from scratch, or a CLIP ViT-B/16, then pretrains on the source domain before target fine-tuning.
axis: initialization
source: "[[lee2022surgical]]"
locator: "Section 2.1, Model architectures and pre-training"
review: draft
---

For each task, the network starts from one of the following initializations before source pretraining: an ImageNet-pretrained [[ResNet-50]] for most tasks; a ResNet-26 trained from scratch for CIFAR-C and CIFAR-Flip; or a CLIP ViT-B/16 pretrained on the CLIP datasets for Camelyon17 and FMoW. After this initialization, the model is pretrained on the source distribution and then fine-tuned on a small labeled target set. The ResNet models are [[Convolutional networks|convolutional networks]] and the CLIP ViT-B/16 is a [[Transformers|transformer]].

```quote
Model architectures and pre-training. For each task, before pre-training on $P_{\mathrm{src}}$, we initialize with a model with ResNet-50 architecture pre-trained on ImageNet, except for experiments with CIFAR-C and CIFAR-Flip, which both use a ResNet-26 trained from scratch, and experiments on Camelyon17 and FMoW, which use a pre-trained CLIP ViT-B/16.
After initialization, we pre-train on the source domain $P_{\mathrm{src}}$ and then fine-tune on a small amount of data from the target domain.
```

## Remarks

- The source calls the CIFAR-10 to CIFAR-10-C task “CIFAR-C”.
- The CLIP ViT-B/16 is a vision transformer; the source later states that its surgical blocks are one embedding layer, 11 attention blocks and a linear classifier (Section 2.1).
