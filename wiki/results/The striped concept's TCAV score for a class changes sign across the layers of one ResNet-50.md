---
type: result
summary: "In one ResNet-50 trained on ImageNet the striped concept's TCAV score is positive for the tiger and leopard classes in the penultimate layer and shows no sensitivity to stripes in earlier layers."
rigor: empirical
provenance: published
source: "[[nicolson2024explaining]]"
locator: "Section 6.1, Figures 3 and 5(c)"
assumes: ["[[ImageNet]]", "[[Activation steering]]"]
unreported: [initialization, objective]
shows: ["[[Interpretability illusions]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Concept activation vectors]]", "[[Probing]]"]
review: draft
---

On a [[ResNet-50]] trained on ImageNet, the [[Concept activation vector|concept activation vector]] of the striped concept gives contradictory [[Concept activation vectors|TCAV]] scores across layers. In `layer4.1` the score suggests that stripes raise the likelihood of the tiger and leopard classes, while the earlier layers show no sensitivity to the concept for those classes; the linear classifiers that produce the vectors reach above 96% accuracy in every layer tested, which the paper reads as the concept being encoded in each of them, so that the disagreement is between the effects of the direction on the output. The same is measured on a synthetic dataset with a known relation between concepts and classes: the consistency error, the distance between the activations reached by perturbing at one layer and by perturbing at a later one, is nonzero for the vectors the standard method finds, larger than the error of the vectors of one layer projected into the next and smaller than the error of random directions. Only 2.1% of the significant scores for a selection of 6 ImageNet classes with 16 concepts had a layer consistency score of zero, against 5.5% on Elements, and 14% and 23% were at most 0.5, so complete disagreement is uncommon but not rare.

```quote
We show the TCAV scores for striped for various classes in a ResNet-50 model trained on ImageNet. The accuracy for the striped vectors in ImageNet is above $96\%$ for all layers tested, suggesting that the concept is encoded by the model in each of the layers. As in Elements, we do not observe consistent TCAV scores across layers. Instead, we observe a large change in the TCAV scores for striped in the penultimate layer, compared to earlier layers. 'layer4.1' suggests striped positively influences the likelihood of the classes tiger and leopard. However, earlier layers suggest that the class is not is not sensitive to the concept. This shows how, depending on the layers that are tested, different conclusions can be drawn.
```

## Method

Concept activation vectors are found by the standard method: a binary linear classifier separates the activations of a layer between a positive probe dataset of images that show the concept and a negative dataset of random images from the training distribution, and its normal is the vector ([[nicolson2024explaining]], Section 10.1). Thirty vectors per concept are trained on the same positive set with different random negative sets, and a two-sided Welch t-test against the scores of random vectors decides significance at $p < 0.01$. The consistency error compares, for a pair of layers, the activation reached by adding the vector of the earlier layer to the activation at that layer and carrying it forward with adding the vector of the later layer; the vectors are scaled so that the perturbed activation stays in distribution (Section 6.1 and Appendix 12.1). The paper compares it with three benchmarks: vectors optimised by gradient descent to minimise the error, which lower-bound it; vectors of one layer projected into the next, which show that vector addition is not preserved; and random vectors and CAVs from random probe datasets, which bound it from above.

## Remarks

The paper's own reading is that the vectors of different layers are not equivalent and represent different components of the same concept, so that the TCAV scores of one concept in different layers measure different tests (Section 6.1). The consistency error depends on how the perturbation is scaled: the paper scales both vectors so that the perturbed activation stays in distribution, and reports that with the scale of the earlier layer fixed and the scale of the later one varied the minimum error is not substantially different (Appendix 12.1). The layer consistency score is the paper's own metric: it counts how many of the layers tested put a concept's significant score on the same side of the null, and says nothing about the size of the effect on the output. The result is on the models and datasets of the paper — a ResNet-50 with the default TorchVision weights, a CNN trained on the synthetic Elements dataset, a melanoma classifier and, in the spatial-dependence experiment of Appendix 14.7, a finetuned ViT-B16 — and the paper does not test language models.