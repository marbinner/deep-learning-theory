---
type: result
summary: In residual networks trained on CIFAR-10 the response of each layer, measured after batch normalization and before the nonlinearity, is smaller than in the plain network of the same depth and falls as the depth grows.
rigor: empirical
provenance: published
source: "[[he2016deep]]"
locator: "Section 4.2, Figure 7"
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
uses: ["[[Residual connection]]"]
unreported: [initialization, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Residual connections]]"]
supports: ["[[Identity shortcuts beat plain networks of the same depth and size]]"]
review: draft
---

Measure, in a trained network, the standard deviation of the output of each $3\times3$ convolutional layer, taken after the batch normalization of that layer and before its nonlinearity, and the residual networks have smaller responses than the plain networks of the same depth. Within the residual networks the responses fall with depth: the 20-, 56- and 110-layer networks of [[he2016deep]] show, in order, smaller magnitudes, so that "an individual layer of ResNets tends to modify the signal less" the more layers there are (Section 4.2 of the source).

The source reads this as evidence for its own account of why the reformulation helps: the residual functions come out closer to zero than the functions they replace, which is what it would mean for the identity mapping to be a reasonable place to start from.

```quote
Fig. 7 shows that ResNets have generally smaller responses than their plain counterparts. These results support our basic motivation (Sec.3.1) that the residual functions might be generally closer to zero than the non-residual functions. [...] We also notice that the deeper ResNet has smaller magnitudes of responses, as evidenced by the comparisons among ResNet-20, 56, and 110 in Fig. 7.
```

## Method

The models are the CIFAR-10 residual and plain networks of Figure 3 of the source at 20, 56 and 110 layers, trained as in [[Identity shortcuts beat plain networks of the same depth and size]]. For each $3\times3$ layer the quantity plotted is the standard deviation of its output over the training set and the channels, after batch normalization and before the nonlinearity, which for the residual networks is the standard deviation of the residual function and not of the whole block; the layers are shown in their order and again ranked by size (Figure 7 of the source).

## Remarks

- The measurement is a picture, not a table: the source gives no numbers for it, and the comparison is between three depths on one data set with one recipe.
- What is measured is the response of the layer inside a network that also has batch normalization after it, so a small standard deviation here says that the layer's output is small next to the scale the normalization sets, and not that the layer computes a small function of its input.
- The direction of the argument matters. The source offers this as support for its hypothesis that the residual form is easier to optimize, not as a proof of it; the hypothesis is tested nowhere else in the paper.