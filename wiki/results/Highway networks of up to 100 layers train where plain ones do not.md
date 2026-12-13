---
type: result
summary: On MNIST, fully connected highway networks keep improving with depth where plain networks of a matched parameter count do, and the 100-layer one reaches a training error an order of magnitude below the 10-layer one.
rigor: empirical
provenance: published
source: "[[srivastava2015highway]]"
locator: "Section 3.1, Figure 1"
uses: ["[[Residual connection]]"]
assumes: ["[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [data, target, initialization, regime]
about: ["[[Residual connections]]"]
review: draft
---

Train a fully connected network on MNIST with a stack of nine, nineteen, forty-nine or ninety-nine layers of a width held fixed within each comparison (50 units per layer for the highway networks, 71 for the plain ones), once plain and once with each layer replaced by a highway layer whose output is a learned convex combination of its transformed input and of its input itself, and the two agree at ten layers while they part company as depth grows: the plain network's training error gets worse as depth grows, and the 100-layer highway network reaches a final training error about an order of magnitude below the 10-layer plain one and on a par with it ([[srivastava2015highway]], Figure 1). The source also reports that the highway networks always converge significantly faster than the plain ones.

```quote
While for 10 layers plain network show very good performance, their performance significantly degrades as depth increases. Highway networks on the other hand do not seem to suffer from an increase in depth at all. The final result of the 100 layer highway network is about 1 order of magnitude better than the 10 layer one, and is on par with the 10 layer plain network. [...] It is also worth pointing out that the highway networks always converge significantly faster than the plain ones.
```

## Method

The networks are a first fully connected layer, then 9, 19, 49 or 99 fully connected plain or highway layers, then a softmax layer, on the MNIST digit classification task, with 50 units per highway layer and 71 per plain layer so that the two have roughly the same number of parameters. Every network is trained by stochastic gradient descent with momentum, and for each depth the hyperparameters — the initial learning rate, the momentum, the decay rate, the activation of the transform branch and, for the highway networks, the initial value of the transform gate bias, searched between $-1$ and $-10$ — are chosen by a random search of 40 runs; the other weights are initialized by the scheme the source cites as (He et al., 2015), which the wiki has no note for, and the transform gate bias is the one weight the search sets rather than initializes. The measured quantity is the cross-entropy error on the training set, and the curves of Figure 1 of the source are for the best run at each depth.

## Remarks

- The finding is on one data set, at four depths, for one architecture family, with the width fixed within a comparison and the hyperparameters of each configuration chosen by its own search. The source gives no confidence intervals; the curves are the best of the runs of each search.
- The gate is learned, so a highway layer sits between a plain layer and a pass-through, and the source says that it never reaches either exactly: "Note that $\sigma(x)\in(0,1),\forall x\in\mathbb{R}$, so the conditions in Equation (4) can never be exactly true" (Section 2.2). The source's own account of the result is read off the learned gates and the block outputs in a figure of a trained network: "highway networks actually utilize the gating mechanism to pass information almost unchanged through many layers" (Section 4). That is an interpretation of a picture and not a measurement of a mechanism.
- The comparison with the residual networks of [[he2016deep]] is not in this paper. Its CIFAR-10 results are against FitNets trained with a pre-trained teacher (Table 1), and [[he2016deep]] reports that highway networks "have not demonstrated accuracy gains with extremely increased depth (e.g., over 100 layers)" (Section 2), which is a claim about accuracy on ImageNet-scale classification and not about the optimization of a fully connected network on MNIST; this paper reaches 100 layers on MNIST and reports that a similar 900-layer highway network on CIFAR-100, at 80 epochs and still training, "so far has shown no signs of optimization difficulties" (Section 3.1), without reporting its accuracy.
- The training error is what is measured, so this is a statement about optimization and not about generalization.