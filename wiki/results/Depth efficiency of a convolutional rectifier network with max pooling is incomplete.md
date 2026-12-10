---
type: result
summary: With rectified linear activation and max pooling, depth efficiency of a deep convolutional network is incomplete, while with product pooling and linear activation it is complete.
rigor: proved
kind: proposition
provenance: published
source: "[[cohen2016convolutional]]"
locator: "Claims 8, 9 and 10, with Section 5.5"
architectures: ["[[Convolutional networks]]"]
about: ["[[Convolutional networks]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
review: draft
---

For the deep network of $L = \log_2 N$ hidden layers with pooling windows of size two, and the shallow network with global pooling in its single hidden layer, both with unshared $1\times 1$ convolutions: with linear activation and product pooling, a weight setting drawn from any continuous distribution gives, with probability one, a score function that the shallow network cannot realize with fewer than $\min\{r_0, M\}^{N/2}$ hidden channels, so depth efficiency is complete. With rectified linear activation and max pooling there are weight settings of the deep network — its first layer non-degenerate, so that the matrix $G$ of the representation functions on the templates is invertible, as the source's construction requires — whose score function the shallow network cannot realize with fewer than $\min\{r_0, M\}^{N/2} \cdot 2/(MN)$ hidden channels, so depth efficiency holds; but a setting drawn from any continuous distribution with a non-vanishing continuous density gives, with positive probability, a score function that a shallow network with a single hidden channel realizes, so it is not complete. The rank gap that gives the lower bounds also bounds the distance in the Frobenius norm, so the shallow network cannot approximate the score function of the deep one either.

```quote
There exist weight settings for a deep ConvNet with ReLU activation and max pooling, giving rise to score functions that cannot be realized by a shallow ConvNet with ReLU activation and max pooling if the number of hidden channels in the latter ($Z$) is less than $\min\{r_{0},M\}^{\nicefrac{{N}}{{2}}}\cdot\frac{2}{M{\cdot}N}$. [...] Then, assuming covering templates exist, with positive probability, we obtain score functions that can be realized by a shallow ConvNet with ReLU activation and max pooling having only a single hidden channel ($Z=1$).
```

> [!notation]
> - $M$ — the number of templates of the input patches, which is also the number of channels of the first, representation, layer.
> - $N$ — the number of input patches, and so the order of the grid tensor of a score function.
> - $Z$ — the number of hidden channels of the shallow network, the network with global pooling in its single hidden layer.
> - $r_0$ — the number of channels of the first hidden layer of the deep network.
> - $G$ — the matrix of the representation functions on the templates.

## Proof

In the source, Sections 5.4 to 5.6. Claim 8 adapts theorem 1 of the source's earlier work: the matricized grid tensor of the deep network has rank at least $\min\{r_0, M\}^{N/2}$ almost always, and that of the shallow network at most $Z$. Claim 9 bounds the rank of the matricized grid tensor of the shallow network by $Z \cdot MN/2$ and gives an explicit weight setting of the deep network whose matricized grid tensor has rank at least $\min\{r_0, M\}^{N/2}$. Claim 10 builds, for any invertible $G$, a weight setting whose grid tensor is "basic" and so realized by one hidden channel, and says that small perturbations keep it so, which gives a set of positive measure. Section 5.5.1 turns the rank gap into a distance: the squared Frobenius distance is at least the sum of the singular values left out. Claims 14 to 16 repeat all of this with weight sharing.

## Remarks

- The lower bounds are for exact realization; the argument of Section 5.5.1 extends them to approximation through the singular values of the matricized grid tensor, and the source presents it as an argument rather than as a theorem with constants.
- "Complete" depth efficiency means that all but a negligible set of weight settings of the deep network are depth efficient; with rectified linear activation and max pooling the source shows only that the complement has positive measure, and its claim that depth efficiency becomes more frequent as the number of channels grows is a simulation at $L = 3$, $M = 3$, $N = 8$ with weights drawn uniformly from $[-1, 1]$ (Figure 5), which it leaves to future work to prove.
- The result compares a deep network with a shallow one of the same architecture family, and says nothing about training or about which of the two a learner finds.
- The source's symbols are `M`, `N`, `Z`, `r_0` as in [[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]], and `L` for the number of hidden layers of the deep network, which here is $\log_2 N$; the `eq.` numbers are those of the source.