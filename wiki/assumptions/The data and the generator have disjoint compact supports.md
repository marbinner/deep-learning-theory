---
type: assumption
summary: The supports of the data distribution and of the generator's distribution are two disjoint compact sets.
axis: data
source: "[[arjovsky2017towards]]"
locator: "Theorem 2.1"
review: draft
---

The support of the distribution of the data and the support of the distribution of the generator's samples are each contained in a compact set, and the two sets are disjoint.

```quote
If two distributions $\mathbb{P}_{r}$ and $\mathbb{P}_{g}$ have support contained on two disjoint compact subsets $\mathcal{M}$ and $\mathcal{P}$ respectively, then there is a smooth optimal discrimator $D^{*}:\mathcal{X}\rightarrow[0,1]$ that has accuracy 1 and $\nabla_{x}D^{*}(x)=0$ for all $x\in\mathcal{M}\cup\mathcal{P}$.
```

## Remarks

- This is the hypothesis of Theorem 2.1 of [[arjovsky2017towards]]. The paper also states the result for two low-dimensional manifolds that do not perfectly align (Theorem 2.2), which is the case it argues is typical of images; the disjoint compact case is the one this wiki records, and the result under it is [[The generator's gradient vanishes as the discriminator approaches its optimum]].
- The assumption rules out the case in which the data and the generator put mass on the same points, such as two discrete distributions with a common atom.
- It says nothing about how close the two supports are: they may be separated by any positive distance, and the conclusion does not depend on that distance.
