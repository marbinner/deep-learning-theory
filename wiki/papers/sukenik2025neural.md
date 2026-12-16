---
type: paper
title: "Neural Collapse is Globally Optimal in Deep Regularized ResNets and Transformers"
authors: [Peter Súkeník, Christoph H. Lampert, Marco Mondelli]
year: 2025
venue: "NeurIPS 2025"
arxiv: "2505.15239"
summary: Proves that global optima of deep regularized ResNets and transformers with LayerNorm are approximately collapsed as depth grows and reduce to an equivalent unconstrained features model.
review: draft
---

## What it shows

- Defines families of deep ResNets and transformers with LayerNorm and one or two linear layers per block (Definitions 3.1 and 3.2), and a generalized unconstrained features model (Definition 3.5) toward which deeply stacked architectures reduce.
- Theorem 4.3: for ResNets and transformers with one linear layer per block, constant weight decay independent of the number of blocks, and a continuous non-negative loss with positive optimum in the generalized unconstrained features model, the last-layer features and classifier of every global optimizer approach a global optimum of that model as the number of blocks tends to infinity.
- Corollary 4.5: for cross-entropy or mean squared error loss, all global optima of those deep single-layer-block ResNets and transformers exhibit approximate neural collapse, with the approximation tightening as depth increases; the data must satisfy Assumption 4.4 (distinct training samples for ResNets, labels determined by the context for transformers).
- Theorem 4.6 and Corollary 4.7 give the same conclusion for ResNets and transformers with two linear layers per block when the weight decay on all parameters except the last-layer weight vanishes faster than $1/\log L$ with depth.
- Lemma 4.2 characterizes the global optima of the generalized unconstrained features model for cross-entropy and mean squared error loss as perfectly collapsed. Experiments on ResNets and transformers (with pre-LayerNorm transformers on IMDB) trained on MNIST, CIFAR10 and IMDB report that the neural-collapse metrics improve as depth increases.

## Limits

The results are about global optima of the regularized training objective, not about the iterates of gradient descent: a global optimizer need not be reached by training. The main statements are for post-LayerNorm ResNets and single-head transformers with one or two linear layers per block, with extensions to vision transformers (Appendix B.1) and pre-LN architectures (Appendix B.2), and the data to balanced classes with one-hot labels satisfying Assumption 4.4. For two linear layers per block and non-vanishing regularization the behavior of the global optima is stated as open; the paper also notes that its construction does not establish deep neural collapse across a constant fraction of the final layers.
