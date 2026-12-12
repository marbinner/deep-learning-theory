---
type: result
summary: When two models are trained on disjoint tasks, permuting one to the other and averaging leaves the merged model far below an ensemble, while merging features within each model and zipping only the first layers recovers much of the gap.
rigor: empirical
provenance: published
source: "[[stoica2024zipit]]"
locator: "Section 5, Tables 1 and 2"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]", "[[ImageNet]]", "[[InfoNCE loss]]", "[[Cross-entropy loss]]", "[[Independent random initializations]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Permutation symmetry and model merging]]"]
unreported: [algorithm]
review: draft
---

[[stoica2024zipit]] train two models from different random initializations on disjoint label sets and merge them without retraining. On disjoint five-class halves of [[CIFAR-10]] with ResNet-20 of width four times the standard, permuting one model to the other by linear sum assignment and averaging gives 58.4% joint accuracy over the ten classes, against 87.4% for an ensemble of the two models; on disjoint 200-class halves of [[ImageNet]] with ResNet-50 the permutation baseline gives 8.6% joint accuracy over 400 classes, against 0.25% chance. Merging features within each model as well as across them raises the CIFAR-10 joint accuracy to 79.1% with all twenty layers zipped, and zipping ten of the fifty ResNet-50 layers reaches 60.9% joint accuracy on ImageNet, which the paper reports as a 20–60% improvement over prior work.

```quote
Prior work in model merging permutes one model to the space of the other then averages them together. While this works for models trained on the same task, we find that this fails to account for the differences in models trained on disjoint tasks. Thus, we introduce “ZipIt!”, a general method for merging two arbitrary models of the same architecture that incorporates two simple strategies. First, in order to account for features that aren’t shared between models, we expand the model merging problem to allow for merging features within each model by defining a general “zip” operation. Second, we add support for partially zipping the models up until a specified layer, naturally creating a multi-head model. We find that these two changes combined account for 20-60% improvement over prior work,
```

## Method

The CIFAR models are ResNet-20 with a four-times width multiplier on CIFAR-10 and an eight-times width multiplier on CIFAR-100, trained from scratch with different initializations on disjoint halves of the classes, with a CLIP-style contrastive loss whose targets are CLIP text encodings of the class names. The ImageNet models are ResNet-50 trained from scratch with cross-entropy on disjoint 200-class halves. The permutation baseline uses linear sum assignment between features; ZipIt merges correlated features within and across the models and can stop after a chosen layer, leaving the rest of each model as a separate head. Joint accuracy is the accuracy over the union of the two label sets, and average accuracy is the mean of the two per-task accuracies (Section 5 and Appendix B).

## Remarks

- The result is empirical. It shows that the permutation-plus-averaging procedure performs poorly on the models tried, not that no permutation of the two models gives a low-loss path; the paper does not search the whole permutation space.
- The CIFAR experiments use a CLIP-style loss rather than cross-entropy, and the paper reports that full zipping with cross-entropy performs worse still, because the later layers of the two models are incompatible. The [[InfoNCE loss]] named here is the wiki's entry for that contrastive loss; the source calls it a CLIP-style loss.
- The training optimizer is not reported in the paper, so `algorithm` is unreported. The width multipliers and the number of layers zipped are experiment details and are given in the text, not as conditions.
- The paper's own bound for merging within a model is for random initialization in a two-layer network (Appendix G), not for the trained networks of the experiments.
- ZipIt still needs the two models to have the same architecture and, for full zipping, compatible output spaces; partial zipping leaves several heads, so the merged model is not a single network in the sense of [[Model soup (definition)|a model soup]].
