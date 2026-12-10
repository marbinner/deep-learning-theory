---
type: result
summary: "A ResNet-18 trained on synthetic images of a circle and a square prefers the object with the larger pixel footprint even when it is less predictive; Waterbirds and CelebA models over-rely on a non-core feature."
rigor: empirical
provenance: published
source: "[[herrmann2024foundations]]"
locator: "Sections 5 and 7, Figures 4 and 6"
shows: ["[[Shortcut learning]]"]
uses: ["[[Shortcut bias (definition)]]", "[[Availability of a feature (definition)]]"]
assumes: ["[[Two Gaussian mixture features with independent amplification]]"]
unreported: [regime]
architectures: ["[[Convolutional networks]]"]
review: draft
---

A ResNet-18 trained on synthetic $224 \times 224$ images in which a circle and a square each carry one of the two features, instantiated as the pixel footprint of the object, prefers the larger object even when the larger object is the less predictive feature: at a footprint ratio $\alpha_{\mathrm{s}} / \alpha_{\mathrm{c}} = 4$ and predictivities $\rho_{\mathrm{s}} < \rho_{\mathrm{c}}$, the [[Shortcut bias (definition)]] of the trained network is positive. On naturalistic datasets the same direction appears: ResNet-18 models trained to classify birds on Waterbirds by the bird and not the background, and faces on CelebA as attractive and not by smiling, are more sensitive to the non-core feature than a Bayes-optimal classifier would be, and reducing the availability of the background — by enlarging the bird, which shrinks the background's pixel footprint, removing background patches, dropping its colour, or filtering its high frequencies — reduces that reliance.

```quote
ResNet18 is biased toward the more available shortcut feature even when it is less predictive than the core feature.
```

## Method

In the synthetic-image experiment, each latent feature becomes an object — $z_{\mathrm{s}}$ a circle, $z_{\mathrm{c}}$ a square — whose colour is determined by its value; the objects are randomly positioned without overlap in a $224 \times 224$ image. The availability of a feature is its pixel footprint, manipulated from a base of 400 px to $1$–$5\times$ larger ($\alpha_{\mathrm{c}} = 1$, $\alpha_{\mathrm{s}} \in [1, 5]$). Models are randomly initialized ResNet-18 trained with MSE loss by Adam at learning rate $10^{-2}$, batch size 64, for up to 100 epochs, taking the best validation accuracy; each $(\rho_{\mathrm{s}}, \rho_{\mathrm{c}})$ predictivity setting is repeated over 10 runs of dataset and initialization, and the bias against the LDA classifier fitted to the vector instantiations is computed over 5 runs, per run. In the naturalistic experiments, images are sampled from Waterbirds (core: bird, non-core: background) and CelebA (core: attractive, non-core: smiling), with the bird predictivity held at $0.99$ while the non-core predictivity is varied; models are ResNet-18 trained with MSE loss and Adam, and the background availability is manipulated by six perturbations — bird size, background patch removal, colour, low-pass filtering, uniform noise and Perlin noise — over at least 500 training runs per perturbation type.

> [!notation]
> - $z_{\mathrm{s}}, z_{\mathrm{c}}$ — the two latent features of the generative framework, instantiated as the circle and the square; the labels are as declared in [[Predictivity of a feature (definition)]].

## Remarks

- The synthetic-image experiment is the instantiation of the generative framework in images: the circle and the square are the two latent features, and the footprint is the amplification, under the conditions of [[Two Gaussian mixture features with independent amplification]]. The naturalistic experiments are outside that framework: Waterbirds and CelebA are images sampled from existing datasets, and predictivity is set by subsampling images rather than by the class-conditional means $\mu_i$ of the framework, so the framework is a condition only on the synthetic-image half of this note.
- On the naturalistic datasets the source does not measure a shortcut bias in the same probe-based sense; it measures the sensitivity of the model to the non-core feature beyond what predictivity alone explains, and reads the gap to the Bayes-optimal classifier as evidence that the non-core feature is more available.
- The naturalistic results are reported for ResNet-18 on Waterbirds and CelebA, and for ImageNet-pretrained ResNet-50 in an appendix; the source does not test other architectures.
- The direction of the manipulation is the point: reducing the availability of the background — not changing its predictivity — is what moves the model toward the core feature, which is the source's evidence that availability, not predictivity alone, drives the reliance. The source's manipulations: enlarging the bird (its mask is scaled up, so the background's pixel share shrinks), masking or removing background patches, desaturating its colour, low-pass filtering it, and adding uniform or Perlin noise.