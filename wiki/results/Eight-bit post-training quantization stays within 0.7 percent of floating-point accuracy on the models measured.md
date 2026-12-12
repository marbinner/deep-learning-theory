---
type: result
summary: On ImageNet, post-training to 8-bit weights and 8-bit activations changes the accuracy of the five convolutional classifiers that the source evaluates by at most 0.73 percentage points.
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

On [[ImageNet]], for the five classifiers ResNet18, ResNet50, MobileNetV2, InceptionV3 and EfficientNet lite, [[Post-training quantization]] of both the weights and the activations to 8 bits with [[Uniform affine quantization]] changes the validation accuracy by at most $0.73$ percentage points relative to the same network in floating point: MobileNetV2 loses $0.73$ points with per-tensor weight quantization and $0.56$ with per-channel, ResNet18, ResNet50 and EfficientNet lite lose at most $0.2$, and InceptionV3 gains $0.28$ with per-tensor and $0.31$ with per-channel. The results are reported at both per-tensor and per-channel granularity of the weight quantizers, and the accuracy of every model with and without quantization is in its Table 6.

```quote
In all cases, we observe that 8-bit quantization of weights and activation (W8A8) leads to only marginal loss of accuracy compared to floating-point (within 0.7%) for all models.
```

## Method

The pipeline is the standard post-training pipeline of the source. It applies [[post-training quantization]] to a network trained in floating point: it first equalizes the dynamic ranges of consecutive layers, then adds the quantizers, sets the weight ranges by the mean squared error criterion, chooses the rounding of the weights, corrects the bias, and sets the activation ranges from a calibration set of unlabeled images. The weights are quantized symmetrically and the activations asymmetrically, and the source reports the results with per-tensor and with per-channel weight quantization.

The models and their floating-point validation accuracies on ImageNet are ResNet18 ($69.68\%$), ResNet50 ($76.07\%$), MobileNetV2 ($71.72\%$), InceptionV3 ($77.40\%$) and EfficientNet lite ($75.42\%$). With per-tensor 8-bit weights and activations the accuracies are $69.60\%$, $75.87\%$, $70.99\%$, $77.68\%$ and $75.25\%$; with per-channel weight quantization they are $69.56\%$, $75.88\%$, $71.16\%$, $77.71\%$ and $75.39\%$. The accuracy of each model is an average over five runs, computed on the validation set of ImageNet.

## Remarks

- The source states the result as within $0.7\%$ for all models in its table (Section 3.6), but its Table 6 gives a loss of $0.73$ percentage points for MobileNetV2 with per-tensor weight quantization. The numbers above are the table's; the note's name keeps the source's rounded claim. The same table reports a larger loss for 4-bit weights, which is not part of this statement.
- The five networks are not equally affected. The source says the drop for 4-bit weights is larger for MobileNetV2 and EfficientNet lite, which use depth-wise separable convolutions, and gives the small per-channel gain at 8 bits as evidence that per-tensor granularity is sufficient at that width.
- The source does not state the training objective, the initialization of the networks or the sizes at which they were trained in the section that reports these numbers, so those parts of the setup are listed as unreported. The networks are the ones training returned, and post-training quantization does not retrain them.
