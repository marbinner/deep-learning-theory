---
type: definition
kind: procedure
summary: A quantization procedure that trains a network with the quantizer simulated in the forward pass, so that the parameters adapt to the quantization error of inference.
axis: algorithm
source: "[[nagel2021white]]"
locator: "Section 4 and Section 4.1, Eq. (36)"
review: draft
---

**Quantization-aware training** (QAT) is a quantization procedure that trains a network with the quantization of its weights and activations simulated in the forward pass, so that the parameters adapt to the quantization error that inference will add. The forward pass applies the quantizer of [[Uniform affine quantization]] where the fixed-point network will apply it, and the backward pass treats the rounding operation as the identity: the gradient of the rounding operator is replaced by one, an approximation called the straight-through estimator, because the true gradient is zero or undefined.

```quote
However, they have limitations, especially when aiming for low-bit quantization of activations, such as 4-bit and below. Post-training techniques may not be enough to mitigate the large quantization error incurred by low-bit quantization. In these cases, we resort to quantization-aware training (QAT). QAT models the quantization noise source (see section 2.3) during training. This allows the model to find more optimal solutions than post-training quantization. [...] This poses an issue because the gradient of the round-to-nearest operation in equation (4) is either zero or undefined everywhere, which makes gradient-based training impossible. A way around this would be to approximate the gradient using the straight-through estimator (STE, Bengio et al. 2013), which approximates the gradient of the rounding operator as $1$:
```

## Remarks

- The source trains QAT from a pre-trained floating-point network and often initializes the quantizers with a post-training method, so [[Post-training quantization]] and quantization-aware training are used together in its pipeline.
- The straight-through estimator is an approximation: the forward pass is quantized, and the backward pass uses the gradient of the unquantized computation at the rounded value. The source says the quantization parameters themselves can also be learned this way, rather than updated by a fixed rule.
- Quantization-aware training needs labeled training data and a hyperparameter search, which the source gives as its cost against post-training quantization; it reports that it enables lower bit-widths, especially for activations.
