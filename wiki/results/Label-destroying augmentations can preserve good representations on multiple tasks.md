---
type: result
summary: "Viewmaker augmentations that stochastically destroy an overlaid downstream feature still let SimCLR learn representations with good linear-probe accuracy on both the object and the overlaid feature tasks."
rigor: empirical
provenance: published
source: "[[tamkin2022feature]]"
locator: "Section 3.3, Tables 1 and 2"
unreported: [initialization]
architectures: ["[[Convolutional networks]]"]
about: ["[[Data augmentation theory]]"]
review: draft
---

On four datasets each carrying two downstream tasks — CIFAR-10 object class with an overlaid shape, digit or letter, and speech digit class with a background-sound class — SimCLR trained with Viewmaker augmentations that stochastically destroy the overlaid feature achieves good linear-probe accuracy on both tasks. On C+Shapes the Viewmaker model reaches 79.8% on CIFAR-10 and 100% on the overlaid shape task, against 76.0% and 100% for expert SimCLR augmentations (Table 1); on C+Digits it reaches 94.3% on the digit task against 86.7% (Table 1). On the speech-plus-sound dataset it reaches 60.8% speech and 97.0% background sound, against 10.1% and 47.2% for spectral expert augmentations (Table 2).

```quote
As shown in Table 1 and Table 2, viewmaker networks are able to achieve good accuracy on both tasks, while expert augmentations frequently achieve lower performance on one or both tasks.
```

## Method

The source pretrains SimCLR for 200 epochs with batch size 256 and temperature 0.1 using a ResNet-18 for images, comparing expert augmentations (SimCLR augmentations for images, SpecAug and WaveAug for audio) with Viewmaker augmentations (Tamkin et al., 2021b) at a distortion budget of 5% of pixels for images and 12.5% for audio (Section 3.2). Linear softmax classifiers are trained for 100 epochs on frozen prepool features separately for each of the two downstream tasks; Tables 1 and 2 report accuracies averaged over three seeds.

## Remarks

- The overlaid features are stochastically obscured by the Viewmaker augmentations; the source measures that the probability of the correct overlaid class is bimodal across augmentations, with many views destroying the feature and many preserving it (Section 3.3 and Appendix C.2).
- The source's linear analysis (Theorem 4.1 of [[tamkin2022feature]]) shows that adding noise to one feature can make gradient descent learn other features faster, which it proposes as a feature-dropout mechanism in multi-task settings.
- The finding is for multiple downstream tasks and synthetic overlaid features; the source notes that the analysis is limited to four synthetic datasets and a linear theoretical model (Section 6).
