---
type: result
summary: Fine-tuning an ImageNet-pretrained model keeps the linear trend on CIFAR-10 reproductions and FMoW-WILDS but changes it on iWildCam-WILDS, and zero-shot prediction on CIFAR-10 follows a different trend closer to but below the diagonal.
rigor: empirical
provenance: published
source: "[[miller2021accuracy]]"
locator: "Section 5 and Figure 5"
assumes: ["[[CIFAR-10]]", "[[ImageNet]]"]
about: ["[[Accuracy on the line]]", "[[Distribution shift]]"]
models: []
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm, regime]
review: draft
---

Models initialized from ImageNet pretraining and then fine-tuned on the in-distribution training set attain better accuracy on both the in-distribution and the shifted test sets, and the effect on the trend differs by task. On CIFAR-10 reproductions and on FMoW-WILDS, fine-tuned models lie on the same trend line as models trained from scratch. On iWildCam-WILDS, the same procedure yields a different trend from the one of the from-scratch models, and the weight decay used for fine-tuning seems to also affect the trend of the fine-tuned models. Zero-shot prediction — an ImageNet model fed resized CIFAR-10 images, restricted to the relevant class subset, with no task-specific training — deviates from the basic trend and forms a different linear trend closer to, but not identical to, the diagonal $x = y$: closer to it because the zero-shot model has no bias toward either distribution, below it because the CIFAR-10 reproductions are harder than CIFAR-10 for current methods. CLIP models with last-layer weights built from class descriptions lie slightly above the basic trend.

```quote
Figure 5 plots OOD performance vs. ID performance
for models trained from-scratch (purely on ID data) and fine-tuned models whose initialization was pretrained on ImageNet.
Across the board, pretrained models attain better performance on both the ID and OOD test sets.
However, fine-tuning affects ID-OOD correlations differently across tasks.
In particular, for CIFAR-10 reproductions and for FMoW-WILDS, fine-tuning produces results that lie on the same ID-OOD trend as purely ID-trained models (Figure 5 left and center).
On the other hand, a similar fine-tuning procedure yields models with a different ID-OOD relationship on iWildCam-WILDS than models trained from scratch on this dataset.
Moreover, the weight decay used for fine-tuning seems to also affect the linear trend (Figure 5 right).
```

## Remarks

- The source conjectures that the different behaviour on iWildCam-WILDS relates to ImageNet encoding robustness-inducing invariances — viewpoint invariance in particular — that the iWildCam-WILDS training set does not contain, while the overhead viewpoint of FMoW-WILDS satellite images gains little from it (Section 5).
- In the language of the Gaussian model of Section 7, a pretrained model is not independent of the shift: pretraining data that carries information about the shift direction can lift a model above the line of the from-scratch models (Section 7.2).
- The zero-shot trend below $x = y$ supports the hypothesis that the accuracy drop under reproduction shifts partially stems from a bias of in-distribution training, and partially from the reproductions being harder than the original test sets (Section 5).