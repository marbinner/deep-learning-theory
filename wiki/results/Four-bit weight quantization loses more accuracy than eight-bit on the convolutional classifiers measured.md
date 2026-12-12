---
type: result
summary: On ImageNet, 4-bit weights with 8-bit activations lose more accuracy than 8-bit weights, from about 1% on three classifiers to 2.5% and 4.2% on the two with depth-wise separable convolutions.
rigor: empirical
provenance: published
source: "[[nagel2021white]]"
locator: "Section 3.6 and Table 6"
about: ["[[Quantization of neural networks]]"]
assumes: ["[[ImageNet]]", "[[Post-training quantization]]", "[[Uniform affine quantization]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [objective, initialization, regime]
review: draft
---

On [[ImageNet]], with the same [[Post-training quantization]] pipeline and the same five classifiers as [[Eight-bit post-training quantization stays within 0.7 percent of floating-point accuracy on the models measured]], quantizing the weights to 4 bits and keeping the activations at 8 bits loses more accuracy than quantizing both to 8 bits. The source reports drops within $1\%$ for ResNet50 and InceptionV3 with both quantizers, $1.06$ percentage points for ResNet18 with per-tensor weight quantization ($0.77$ with per-channel), and a drop of $2.5\%$ for MobileNetV2 and $4.2\%$ for EfficientNet lite with per-tensor weight quantizers. Per-channel weight quantization raises the accuracy of EfficientNet lite by $2.8\%$ over the per-tensor quantizer and brings it within $1.4\%$ of floating point.

```quote
However, the picture changes when weights are quantized to 4 bits (W4A8). For ResNet18/50 and InceptionV3 the accuracy drop is still within 1% of floating-point for both per-tensor and per-channel quantization. However, for more efficient networks, such as MobileNetV2 and EfficientNet lite, the drop increases to 2.5% and 4.2% respectively for per-tensor quantization. This is likely due to the quantization of the depth-wise separable convolutions. Here, per-channel quantization can show a significant benefit, for example, in EfficientNet lite per-channel quantization increases the accuracy by 2.8% compared to per-tensor quantization, bringing it within 1.4% of full-precision accuracy.
```

## Method

The pipeline and the networks are those of the previous result: the source applies post-training quantization to ResNet18, ResNet50, MobileNetV2, InceptionV3 and EfficientNet lite, all trained on ImageNet. The weights are quantized to 4 bits and the activations to 8 bits, with the weight ranges set by the mean squared error criterion and the activation ranges set from a calibration set. The source reports the results with per-tensor and with per-channel weight quantizers, and the accuracy of each model is an average over five runs on the validation set.

## Remarks

- The larger loss is attributed by the source to the depth-wise separable convolutions of MobileNetV2 and EfficientNet lite, which have few weights per output channel and a wide spread of their magnitudes. The source reports that per-channel quantization narrows that gap, and that its cross-layer equalization does so for the 8-bit quantizer.
- The source's sentence groups ResNet18 with ResNet50 and InceptionV3 as within $1\%$ (Section 3.6), while its Table 6 gives $1.06$ points for ResNet18 with per-tensor weight quantization; the numbers above are the table's.
- The 4-bit result is the one that shows why the pipeline of the source has more steps than setting a range: at 8 bits the loss is already under a percentage point, and the corrections matter at the lower width.
- The source does not state the training objective, the initialization or the sizes at which these networks were trained in the section that reports the numbers, so those parts are listed as unreported.
