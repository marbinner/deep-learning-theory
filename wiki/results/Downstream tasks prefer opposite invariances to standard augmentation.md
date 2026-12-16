---
type: result
summary: "MoCo-v2 models pretrained with spatial-only or appearance-only augmentations show an invariance trade-off: appearance-trained features outperform spatial on pose tasks, outperform default on 300W, and are below default on Leeds Sports Pose."
rigor: empirical
provenance: published
source: "[[ericsson2021why]]"
locator: "Section 5 and Table 5"
unreported: [initialization]
architectures: ["[[Convolutional networks]]"]
about: ["[[Data augmentation theory]]"]
review: draft
---

MoCo-v2 models with a ResNet-50 encoder are pretrained on ImageNet for 200 epochs with three augmentation schemes: default (spatial and appearance), spatial only (crops and horizontal flips) and appearance only (color jitter, grayscale and blur). Linear readouts on frozen features show that recognition datasets (CIFAR10, Caltech101, Flowers) are best with default or spatial augmentation, while on the pose-related 300W facial-landmark task appearance augmentation reaches $R^2=0.68$, against $0.47$ for default and $0.17$ for spatial (Table 5). On the Leeds Sports Pose task the default model reaches $0.29$ and the appearance model $0.25$ $R^2$ (Table 5). The source concludes that pose-related tasks benefit from appearance-style augmentations while default augmentations under-perform on them.

```quote
On our classification tasks, representations trained on default or spatial-style augmentations dominate. Pose-related tasks benefit from appearance-style augmentations, where default augmentations under-perform.
```

## Method

The source pretrains three MoCo-v2 ResNet-50 models on ImageNet for 200 epochs with default, spatial and appearance augmentations, and compares them on frozen features with randomly initialized and supervised backbones by ridge or logistic regression with 5-fold cross-validation over regularization values (Section 5, Table 5). Downstream tasks are CIFAR10, Caltech101 and Flowers classification, 300W and CelebA facial landmark regression, and Leeds Sports Pose estimation; Table 5 reports mean and standard deviation over folds for each model.

## Remarks

- The spatial augmentations (crop and flip) remove pose-related variation from the representation, which is the kind of invariance that hurts a task whose label is a spatial coordinate (the source's Section 1 and Section 5).
- The source also finds that a fusion of spatial and appearance features performs better across tasks than either alone (Table 5), and that the same trade-off appears in other self-supervised methods (Appendix F, Figure F.1).
- The comparison is empirical for these models, augmentation schemes and downstream tasks; it does not establish which representation dimension or nonlinear head would be needed to recover the pose information from a default-pretrained model.
