---
type: paper
title: "On the Number of Linear Regions of Deep Neural Networks"
authors: [Guido Montúfar, Razvan Pascanu, Kyunghyun Cho, Yoshua Bengio]
year: 2014
venue: "Advances in Neural Information Processing Systems 27 (NIPS 2014), 2924-2932"
arxiv: "1402.1869"
summary: Counts the linear regions of piecewise linear networks, with a Zaslavsky bound for one hidden layer and an exponential-in-depth lower bound for rectifier and maxout networks built by folding the input.
review: draft
---

## What it shows

- The maximum number of linear regions of a network with one hidden layer is at most the sum over $j$ of binomials of the hidden width taken $j$ at a time, attained by a construction; the bound is a count of the cells of a hyperplane arrangement (Zaslavsky).
- A construction that folds the $n_0$ input coordinates into $\lfloor n_i/n_0 \rfloor$ blocks per layer through one hidden layer, and replicates the computation of a layer on each block in every deeper layer, reaches at least $\bigl(\prod_{i=1}^{L-1}\lfloor n_i/n_0\rfloor^{n_0}\bigr)\sum_{j=0}^{n_0}\binom{n_L}{j}$ regions, which for equal widths $n$ and input dimension $n_0$ is exponential in the depth.
- A maxout network with $L$ layers of width $n_0$ and rank $k$ can compute functions with at least $k^{L-1}k^{n_0}$ linear regions, exponential in the depth; a single maxout layer's maximal count is lower bounded by $k^{\min\{n,m\}}$ and upper bounded by $\min\{\sum_{j=0}^{n}\binom{k^2 m}{j},\, k^m\}$.

## Limits

The exponential lower bound is a worst case over the parameters of a folded construction: it counts the regions of one explicit family of networks, not the typical region count of a random one, and it assumes every hidden layer is at least as wide as the input. The paper does not connect the region count to generalization or to trainability.