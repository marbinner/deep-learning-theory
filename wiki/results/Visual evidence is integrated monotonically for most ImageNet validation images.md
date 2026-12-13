---
type: result
summary: "For 98.45% of the ImageNet validation images, the class score of a VGG-16 classifier under the extremal mask of area a1 is no greater than under the mask of a larger area a2, for every pair of areas below the optimal area."
rigor: empirical
provenance: published
source: "[[fong2019extremal]]"
locator: "Section 4.3"
assumes: ["[[ImageNet]]"]
unreported: [initialization, objective, algorithm]
shows: []
quantity: []
uses: []
models: []
architectures: ["[[Convolutional networks]]"]
about: ["[[Feature visualization]]"]
review: draft
---

For an image classifier $\Phi$ that maps an image to a scalar output — the source takes the classification score before the softmax for the ground-truth class — the extremal perturbation of area $a$ is the mask ${\bm{m}}_{a}$ of that area that maximizes the output under the mask, and the optimal area $a^{\star}$ is the smallest area whose output reaches a lower bound $\Phi_{0}$. The source hypothesises that hiding evidence from the network only lowers the confidence, so that the effect of maximal perturbations should be ordered consistently with their size:

$$a_{1}\leq a_{2}~\Rightarrow~\Phi({\bm{m}}_{a_{1}}\otimes{\bm{x}})\leq\Phi({\bm{m}}_{a_{2}}\otimes{\bm{x}}).$$

Empirically, this monotonicity holds for $98.45\%$ of the [[ImageNet|ImageNet validation images]] on a [[Convolutional networks|VGG-16]] classifier, which the source reads as evidence that evidence is in most cases integrated monotonically by the network.

```quote
When this output is the confidence score for a class, we hypothesise that hiding evidence from the network would only make the confidence lower, i.e., we would expect the effect of maximal perturbations to be ordered consistently with their size:

$$a_{1}\leq a_{2}~\Rightarrow~\Phi({\bm{m}}_{a_{1}}\otimes{\bm{x}})\leq\Phi({\bm{m}}_{a_{2}}\otimes{\bm{x}})$$

(8)

However, this may not always be the case. In order to quantify the frequency of this effect, we test whether eq. 8 holds for all $a_{1},a_{2}<a^{\star}$, where $a^{\star}$ is the optimal area of the extremal perturbation (eq. 3, where $\Phi_{0}=\Phi({\bm{x}})$). Empirically, we found that this holds for 98.45% of ImageNet validation images, which indicates that evidence is in most cases integrated monotonically by the network.
```

> [!notation]
> - $\Phi$ — the image classifier, mapping an image to the scalar output the analysis reads; the source takes it as the classification score before the softmax for the ground-truth class.
> - ${\bm{x}}$ — the input image.
> - ${\bm{m}}_{a}$ — the mask of area $a$ that maximizes the model's output under the mask.
> - $a$ — the area a mask preserves, as a fraction of the image's pixels; $a_{1}$ and $a_{2}$ are two areas below the optimal area $a^{\star}$, the pair the monotonicity is tested on.
> - $a^{\star}$ — the smallest area whose output reaches the lower bound $\Phi_{0}$.
> - $\Phi_{0}$ — the lower bound on the model's output that the extremal mask must reach; the source sets it to the score on the unperturbed image.

## Method

The source measures monotonicity over the ImageNet validation set with the VGG-16 network, using the preservation formulation: $\Phi({\bm{x}})$ is the classification score before the softmax that the network associates to the ground-truth class, and the masks are computed for areas $a\in\{0.05,0.1,0.2,0.4,0.6,0.8\}$ (Section 4, implementation details). For each image it tests whether equation 8 holds for all $a_{1},a_{2}<a^{\star}$, where $a^{\star}$ is the optimal area of the extremal perturbation and $\Phi_{0}=\Phi({\bm{x}})$; $98.45\%$ of the images pass, and the source reports the result as evidence that evidence is in most cases integrated monotonically by the network (Section 4.3).

## Remarks

- The finding is about one classifier, VGG-16, on the ImageNet validation set; the source does not report the fraction for other architectures or datasets.
- The monotonicity is empirical: it holds for most images, not all, and the source states that it may not always be the case.
- The masks are optimized with an approximate solver, so the computed mask is not claimed to be the exact optimum of the constrained problem; the measurement is of the masks the method computes.
- The source connects the ordering to sorting and investigating how information is integrated by the model in order of importance (Section 4.3); Section 5 applies the same area-based analysis to channel masks of intermediate layers, where the class score rises with the number of channels kept (Figure 8).