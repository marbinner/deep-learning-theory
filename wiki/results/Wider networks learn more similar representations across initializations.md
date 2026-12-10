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
review: draft
---

For convolutional networks whose layer width is varied, the [[Centered kernel alignment (definition)|centered kernel alignment]] between two networks trained from different random initializations on [[CIFAR-10]] grows with the width, and approaches $1$ as the width grows. The similarity of earlier layers saturates at a smaller width than the similarity of later layers. A network is generally more similar to another network of the same width than to the widest network that was trained.

```quote
In Figure 6, we show CKA between networks with different layer widths. Like Morcos et al. (2018), we find that increasing layer width leads to more similar representations between networks. As width increases, CKA approaches 1; CKA of earlier layers saturates faster than later layers. Networks are generally more similar to other networks of the same width than they are to the widest network we trained.
```

## Method

The networks have the Width-$m$ architecture of the source's Appendix E, a convolutional network with batch normalization whose every channel count is the width $m$, and the widths are the ones the source varies. The CKA values are computed between ten networks, on the CIFAR-10 test set, and the shaded regions of the source's figure are jackknife standard errors. The source does not list the widths it used in its text or its appendix, and it reports neither the distribution of the initializations, nor the training loss, nor the optimizer.

## Remarks

- The source attributes the same finding to the projection-weighted canonical correlation analysis of Morcos et al. 2018, and reports that its result agrees with it.
- The source reports both that the similarity to the widest network it trained grows with width and that a network is more similar to another network of its own width than to that widest network ([[kornblith2019similarity]], Figure 6).
