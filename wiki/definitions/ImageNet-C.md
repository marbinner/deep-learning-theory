---
type: definition
kind: object
family: dataset
summary: "ImageNet with common corruptions, a benchmark of robustness: 75 corruptions of the ImageNet validation images, scored by the Corruption Error."
axis: data
source: "[[hendrycks2019benchmarking]]"
locator: "Section 4.1"
modality: image
task: "Image classification: the class of a corrupted ImageNet validation image."
input-size: The size of one ImageNet validation image, which the corruptions are applied to.
synthetic: yes
review: draft
---

**ImageNet-C** is a benchmark of image-classification robustness to common corruptions, made by applying algorithmically generated corruptions to the validation images of [[ImageNet]]. It consists of 15 corruption types, drawn from the noise, blur, weather and digital categories, each with five levels of severity, for 75 distinct corruptions; every corruption is applied to the ImageNet validation images to test a network that was not trained on ImageNet-C ([[hendrycks2019benchmarking]], Section 4.1). The corruption robustness it measures is the average-case performance of a classifier $f$ over a set of corruption functions $C$, against the worst-case performance on small, additive, classifier-tailored perturbations, and it is scored by the Corruption Error: for a corruption type $c$ at severity $s$, the top-1 error $E_{s,c}^{f}$ of $f$ is summed over the five severities and divided by the sum of AlexNet's top-1 errors over the same five severities, and the mean of these 15 values is the mean Corruption Error (mCE) ([[hendrycks2019benchmarking]], Sections 3 and 4.2). The benchmark is designed for testing a pre-existing network and not for training: networks should be trained on datasets such as ImageNet and not on the ImageNet-C corruptions.

> [!notation]
> - $c$ — a corruption type, one of the 15 the benchmark applies.
> - $C$ — the set of corruption functions the benchmark draws $c$ from.
> - $s$ — the level of severity of a corruption, from $1$ to $5$.
> - $E_{s,c}^{f}$ — the top-1 error of the classifier $f$ on images of corruption type $c$ at severity $s$.

```quote
The ImageNet-C benchmark consists of 15 diverse corruption types applied to validation images of ImageNet. [...] Each corruption type has five levels of severity since corruptions can manifest themselves at varying intensities. [...] Overall, the ImageNet-C dataset consists of 75 corruptions, all applied to ImageNet validation images for testing a pre-existing network.
```

## Remarks

- The corruptions are algorithmically generated and saved as lightly compressed JPEGs, so an image corrupted by, say, Gaussian noise is also slightly corrupted by JPEG compression (Section 4.1).
- The paper defines a second measure, the Relative Corruption Error: the sum of the five severity errors minus the clean top-1 error, divided by the same quantity for AlexNet; averaging the 15 values gives the Relative mCE, which tracks a classifier's accuracy decline in the presence of corruptions (Section 4.2).
- The paper does not state the number of examples in ImageNet-C, only that the 75 corruptions are all applied to the ImageNet validation images, so the count is left out; it also does not state a class count for ImageNet-C, though the classifier it scores has an output space of the 1000 ImageNet classes.
- [[CIFAR-10]]-C, Tiny ImageNet-C, ImageNet $64\times 64$-C and Inception-sized editions are provided as further editions (Section 4.1).
