---
type: definition
kind: procedure
summary: A quantization procedure that converts a network trained in floating point into a fixed-point one without retraining it, using at most a small calibration set.
axis: algorithm
source: "[[nagel2021white]]"
locator: "Section 3"
review: draft
---

**Post-training quantization** (PTQ) is a quantization procedure that takes a network trained in floating point and converts it into a fixed-point network without the original training pipeline. It sets the quantization parameters of the weights and the activations, and may use a small calibration set of unlabeled examples to do so, but it does not train the network end to end: having almost no hyperparameter tuning, it is usable via a single API call as a black-box method to quantize a pretrained network. Its choices are the quantization scheme of [[Uniform affine quantization]], the granularity at which the parameters are set, the ranges that the quantizers cover, and the rounding of the weights.

```quote
Post-training quantization (PTQ) algorithms take a pre-trained FP32 network and convert it directly into a fixed-point network without the need for the original training pipeline. These methods can be data-free or may require a small calibration set, which is often readily available. Additionally, having almost no hyperparameter tuning makes them usable via a single API call as a black-box method to quantize a pretrained neural network in a computationally efficient manner.
```

## Remarks

- The source distinguishes two regimes: post-training quantization, which it calls a push-button approach, and [[Quantization-aware training]], which retrains the network with the quantizer simulated. It reports that PTQ suffices for 8-bit quantization close to floating-point accuracy, while lower bit-widths usually need the second.
- A post-training method may still change the network after training, for example by rescaling pairs of consecutive layers or by correcting the bias, and the source's pipeline does. What it does not do is run the training procedure that produced the floating-point weights.
- The quantization error of a post-training method is measured on the trained network it starts from: the weights are the ones training returned, and the method chooses how to represent them.
