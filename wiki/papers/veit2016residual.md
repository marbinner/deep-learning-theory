---
type: paper
title: "Residual Networks Behave Like Ensembles of Relatively Shallow Networks"
authors: [Andreas Veit, Michael Wilber, Serge Belongie]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1605.06431"
summary: Reads a residual network as a collection of paths and reports that deleting or reordering its residual blocks at test time degrades performance little and smoothly.
review: draft
---

## What it shows

- Rewrites a residual network as a sum over $2^n$ paths through its residual blocks, each path entering or skipping each block (Section 3).
- Deletes individual residual modules from trained residual networks on CIFAR-10 and ImageNet at test time: deleting one module has little effect on error, unlike deleting a layer from VGG, while deleting downsampling modules has a modest effect (Section 4.1, Figures 3 and 4).
- Deletes increasing numbers of residual modules at test time and reports that error rises smoothly as the number of remaining paths falls (Section 4.2, Figure 5(a)).
- Reorders residual networks by swapping randomly chosen pairs of compatible building blocks at test time and reports that error rises smoothly as the Kendall tau rank correlation between the original and reordered order falls (Section 4.3, Figure 5(b)).
- Measures the gradient carried by sampled paths of different lengths and reports that paths longer than about 20 modules contribute little gradient in a 54-module network; training on paths of the effective length alone matches training the full network (Section 5, Figure 6).

## Limits

The paper is an empirical lesion study on CIFAR-10 and ImageNet with pre-activation residual networks and a 15-layer VGG comparison; it states no theorem about the size of the effect of deleting or reordering a block. The experiments are at test time on networks trained with the standard recipe of He et al. 2016 without stochastic depth, and the paper does not report an optimizer or loss beyond citing that recipe. The path interpretation is a rewriting of the architecture, not a claim that each path is trained as an independent member of an ensemble.
