---
type: result
summary: "Without stochastic cropping or flipping, dynamic mask resampling improves downstream linear-probe accuracy over static masking in CNN autoencoders on CIFAR-10 and ViT-Base on ImageNet-100."
rigor: empirical
provenance: published
source: "[[medinamoreira2026hidden]]"
locator: "Section 5, Figure 1"
assumes: ["[[CIFAR-10]]", "[[ImageNet-100]]", "[[Masked reconstruction objective]]", "[[Masked pretraining protocol without image augmentation]]"]
unreported: [initialization]
shows: []
uses: ["[[Masking ratio]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

In masked-autoencoder pretraining of a [[Convolutional networks|CNN autoencoder]] on [[CIFAR-10]] and a ViT-Base [[Transformers|vision transformer]] on [[ImageNet-100]] under the [[Masked pretraining protocol without image augmentation]], dynamic mask resampling (a fresh mask at each presentation) attains higher downstream linear-probe accuracy than static masking (one fixed mask per image). The comparison holds without stochastic cropping or flipping during pretraining and across masking ratios.

```quote
We test the qualitative mask-diversity prediction in CNN autoencoders on CIFAR-10 and ViT-Base on ImageNet-100. Without stochastic cropping or flipping during pretraining, dynamic masking improves downstream accuracy over static masking in both architectures (Fig. 1(b,c)); see Fig. 7 for ViT top-1 accuracy.
```

## Method

Appendix H.1 of [[medinamoreira2026hidden]] gives the protocol. For CIFAR-10, a 854,563-parameter convolutional autoencoder is pretrained on a balanced 40,000-image training subset over five independent encoder-initialization and data-split seeds, with 10,000 validation and 10,000 test images and an AdamW optimizer; the frozen representation is the global average of the encoder output and a linear probe is fitted per encoder. For ImageNet-100, a ViT-Base/16 encoder with an eight-block decoder is pretrained for 100 epochs with AdamW (peak learning rate $7.5\times10^{-5}$, weight decay $0.05$, effective batch size $128$, implemented without cropping or flipping as batches of $64$ with two gradient-accumulation steps), and a frozen linear probe reports validation top-5 accuracy. In both setups, static masking fixes one mask per training image and dynamic masking draws a fresh mask at every presentation; Figure 1(b,c) plots downstream accuracy against masking ratio.

## Remarks

- The paper reports that reintroducing random resized cropping and horizontal flipping to pretraining narrows the static–dynamic gap in ViT mainly because static masking improves (Section 5, Figure 5); the statement above is restricted to the unaugmented protocol.
- The source reports five seeds for CIFAR-10 and deterministic image preprocessing, but does not give the distribution of the encoder weight initialization in the main comparison, so initialization is listed as unreported.
