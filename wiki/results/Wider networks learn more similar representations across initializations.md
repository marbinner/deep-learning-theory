---
type: result
summary: In convolutional networks trained from different initializations on CIFAR-10, the centered kernel alignment between networks grows with layer width, and the similarity of early layers saturates first.
rigor: empirical
provenance: published
source: "[[kornblith2019similarity]]"
locator: "Section 6.2, Figure 6"
assumes: ["[[CIFAR-10]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Representational similarity]]"]
quantity: ["[[Centered kernel alignment (definition)]]"]
about: ["[[Randomness of learned features at finite width]]"]
review: draft
---

For convolutional networks whose layer width is varied, the [[Centered kernel alignment (definition)|centered kernel alignment]] between two networks trained from different random initializations on [[CIFAR-10]] grows with the width, and approaches $1$ as the width grows. The similarity of earlier layers saturates at a smaller width than the similarity of later layers. A network is generally more similar to another network of the same width than to the widest network that was trained.

```quote
In Figure 6, we show CKA between networks with different layer widths. Like Morcos et al. (2018), we find that increasing layer width leads to more similar representations between networks. As width increases, CKA approaches 1; CKA of earlier layers saturates faster than later layers. Networks are generally more similar to other networks of the same width than they are to the widest network we trained.
```

## Method

The networks have the convolutional architecture the source's Appendix E calls Width-$n$ (Table E.3), a network with batch normalization whose every channel count is that width, and the widths are the ones the source varies; this note writes the width $m$, as [[Notation for data and models]] declares. The CKA values are computed between ten networks, on the CIFAR-10 test set, and the shaded regions of the source's figure are jackknife standard errors. The source does not list the widths it used in its text or its appendix, and it reports neither the distribution of the initializations, nor the training loss, nor the optimizer.

## Remarks

- The source states that, like [[morcos2018canonical]], it finds that increasing layer width leads to more similar representations between networks ([[kornblith2019similarity]], Section 6.2, Figure 6).
- On [[Randomness of learned features at finite width]]: the source measures how alike the [[Centered kernel alignment (definition)|centered kernel alignment]] of two networks trained on [[CIFAR-10]] from different random initializations is as a function of the layer width $m$: it grows with the width and approaches $1$, and the early layers saturate first. The reading of this as one half of the problem's question — the seed-to-seed spread of the learned features itself, measured against the width, in convolutional networks — is the wiki's, not the paper's: the paper does not use the word seed, does not use the words feature spread, and does not connect the finding to any question about feature selection at large width.
- The source reports that a network is more similar to another network of its own width than to the widest network it trained ([[kornblith2019similarity]], Section 6.2). Its Figure 6 plots the similarity to that widest network against the width; the text does not say what that curve does.
