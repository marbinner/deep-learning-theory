---
type: result
summary: Under a non-degenerate first layer and covering templates, a convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates.
rigor: proved
kind: proposition
provenance: published
source: "[[cohen2016convolutional]]"
locator: "Claim 4, with Claims 3, 5 and 6"
architectures: ["[[Convolutional networks]]"]
about: ["[[Convolutional networks]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
review: draft
---

For a network whose input is $N$ patches taken from a finite set of $M$ templates, whose first layer applies $M$ representation functions to every patch and whose hidden layers are $1\times 1$ convolutions with unshared weights followed by an activation and pooling, the network realizes every grid tensor on those templates when the activation is the rectified linear unit and the pooling is the maximum, provided the templates are covering and the first-layer functions are non-degenerate: $Z \ge 2 M^N$ hidden channels of the shallow network suffice. The same holds with linear activation and product pooling, which is the convolutional arithmetic circuit. With rectified linear activation and average pooling, neither the shallow nor the deep network is universal: the matrix arranged from its grid tensor has rank at most $2$ for the shallow network and at most $2 M^{N/4}$ for the deep one, and this stays true when the receptive field of the shallow network is widened to `w × h` with `w·h < N/2 + 1 − log_M N`, the window still covering less than half the feature maps that precede it.

```quote
Assuming covering templates exist, with ReLU activation and max pooling the shallow ConvNet is universal (hence so is the deep). [...] We will show that $Z{\geq}2{\cdot}M^{N}$ suffices. [...] With ReLU activation and average pooling, both the shallow and deep ConvNets are not universal. [...] Consider the network illustrated in fig. 3, obtained by expanding the conv receptive field in the shallow ConvNet from $1\times 1$ to $w{\times}h$, where $w{\cdot}h<\nicefrac{{N}}{{2}}+1-\log_{M}{N}$ (conv windows cover less than half the feature maps that precede them). Such a network, when equipped with ReLU activation and average pooling, is not universal.
```

> [!notation]
> - $M$ — the number of templates of the input patches, which is also the number of channels of the first, representation, layer.
> - $N$ — the number of input patches, and so the order of the grid tensor of a score function.
> - $Z$ — the number of hidden channels of the shallow network, the network with global pooling in its single hidden layer.
> - $s$ — the dimension of one input patch.

## Proof

In the source, Section 5.4. The positive results read the grid tensor of the shallow network as a generalized CP decomposition and of the deep one as a generalized hierarchical Tucker decomposition (equations 6 and 7 of the source), and realize an indicator tensor of order $N$ with $Z = 2$ channels; Claim 3 is the same argument with linear activation and product pooling, where the ordinary CP decomposition realizes any tensor with $Z \ge M^N$. The negative results arrange the grid tensor as a matrix and bound its rank: rank $2$ for the shallow network and at most $2 M^{N/4}$ for the deep one with sum pooling (Claim 5, which the source says is equivalent to average pooling in expressive power), and, for the widened receptive field, rank at most `N·M^{wh−1}`, which the assumption `wh < N/2 + 1 − log_M N` makes less than $M^{N/2}$ (Claim 6), where `w` and `h` are the width and the height of the receptive field.

## Remarks

- This is a statement about representation, not about learning: it says which functions the architecture can realize with a suitable setting of the weights, and says nothing about training finding one.
- The result is stated on a grid of a finite set of templates, not on the whole of $(\mathbb{R}^s)^N$. "Covering templates" are templates whose grid fixes the score function everywhere, and their existence is assumed; the source argues for it from the statistics of natural image patches and refers to its earlier work (Appendix A), which is an argument and not a theorem.
- Non-degeneracy of the first layer holds for the standard neuron $f(x) = \sigma(w^\top x + b)$ with any sigmoidal activation and with the rectified linear unit (Claim 1 of the source).
- The source's symbols are `M` for the number of templates and of the channels of the representation layer, `N` for the number of patches, `s` for the patch dimension, `Z` for the hidden channels of the shallow network, `r_l` for the channels of hidden layer `l`, `F` for the matrix of the representation functions on the templates and `g` for the activation-pooling operator; this page uses `M`, `N`, `s`, `Z` and `r_0` as here and writes the activation $\varphi$.
- The theorem says nothing about which of the two pooling choices a trained network prefers: it compares what each can represent at unlimited size, and the source draws from it that increasing the size alone does not suffice with average pooling.