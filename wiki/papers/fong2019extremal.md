---
type: paper
title: "Understanding Deep Networks via Extremal Perturbations and Smooth Masks"
authors: [Ruth Fong, Mandela Patrick, Andrea Vedaldi]
year: 2019
venue: "IEEE/CVF International Conference on Computer Vision (ICCV) 2019"
arxiv: "1910.08485"
summary: Introduces extremal perturbations — the smallest smooth mask of a given area that preserves a model's response — as a hyper-parameter-free perturbation analysis, and applies it to intermediate layers.
review: draft
---

## What it shows

- Introduces the extremal perturbation of an input: for each area $a$, the mask $\bm{m}_{a}$ of that area maximizes the model's output under the mask, and the extremal mask is the smallest one whose output reaches a lower bound $\Phi_{0}$, so that any smaller mask does not (Equations 2 and 3 and the interpretation that follows). The paper writes the model $\Phi$ and its scalar output on an image.

> [!notation]
> - $a$ — the area a mask preserves: the fraction of the input image's pixels kept.
> - $\bm{m}_{a}$ — the mask of area $a$ that maximizes the model's output under the mask.
> - $\Phi$ — the model, mapping an image to the scalar output the analysis reads.
> - $\Phi_{0}$ — the lower bound on the model's output that the extremal mask must reach.
- Introduces a parametric family of smooth masks that removes the tunable hyper-parameters of earlier perturbation methods, and reports that the masks are computed by solving the constrained optimization with a ranking-based area loss whose weight $\lambda$ is set as large as numerics allow, like a logarithmic barrier (Sections 3.3 to 3.5).
- Reports a pointing game on PASCAL VOC and MS COCO in which the extremal perturbation masks are competitive with the strongest competing methods on VGG16 and ResNet50 (Section 4.2), and reports that the preservation curve of the perturbed output is ordered consistently with the area for $98.45\%$ of ImageNet validation images (Section 4.3).
- Extends the perturbation analysis to intermediate layers: a channel-wise mask selects the channels whose activations, when preserved, keep the class score above its original value, and feature inversion of the perturbed activations shows which parts of the image the salient channels encode (Sections 5 and 5.1, GoogLeNet layer inception4d).
- Reports that averaging the optimal channel masks over the images of a class finds channels whose feature inversions are highly class-specific (Section 5.2).

## Limits

- The pointing game and the monotonicity measurement are on image classifiers, VGG16 and ResNet50 for the pointing game and the class-score output for the monotonicity; the intermediate-layer analysis is on one layer of GoogLeNet.
- The masks are optimized with an approximate solver; the paper does not claim that the computed mask is the exact optimum of the constrained problem.