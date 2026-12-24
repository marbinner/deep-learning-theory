---
type: hub
aliases: [Feature learning in neural networks]
summary: What representations do networks build, by what mechanism, and when do learned features beat fixed ones?
symbol: '\phi(x)'
---

A kernel method uses features fixed in advance; a neural network changes its features during training. Most of the gap between the two on real data is attributed to this, yet feature learning is the least understood part of deep learning theory. This hub covers the separation between kernels and networks, the solvable models in which a feature must be found, the structure of the representations that training produces, and the learning signals that shape them.

## Kernels versus features

- [[Lazy and rich regimes]] — two ends of a spectrum: weights barely move and the model stays linear, or features change substantially.
- [[Limitations of the kernel regime]] — target functions that networks learn efficiently but that any kernel method needs far more samples for.
- [[Neural network Gaussian process]] — the distribution over functions of an infinitely wide network at initialization, in which no features are learned.
- [[Maximal update parametrization]] — the scaling in which every layer learns features in the infinite-width limit.
- [[Bayesian feature learning at finite width]] — how the posterior kernel of a Bayesian network adapts to data when width is comparable to sample size.
- [[Conjugate kernel]] — the kernel of the last hidden layer's features, whose spectrum after training shows what the network has learned.

## Solvable models of feature learning

- [[Single-index models]] — targets that depend on the input through one direction, the simplest setting in which a feature must be found.
- [[Information exponent]] — the property of a single-index target that sets how many samples online SGD needs to find the direction.
- [[Multi-index models]] — targets that depend on a low-dimensional subspace of the input.
- [[Staircase property]] — hierarchical targets in which each learned component makes the next one learnable.
- [[Feature learning after one gradient step]] — a single large step on the first layer already adds a low-rank, task-relevant spike to random features.
- [[Sparse parity]] — learning a parity over a few hidden coordinates, with a long plateau that hides steady progress.
- [[Learning dynamics of deep linear networks]] — exact solutions in which the singular modes of the data are learned one after another.
- [[Neuron alignment and condensation]] — from small initialization, hidden units align to a few directions before they grow.
- [[Average gradient outer product]] — the claim that trained first-layer weights match the expected outer product of input gradients, and the kernel machines built on it.
- [[Hierarchical learning and backward feature correction]] — deep networks learn hierarchical targets by refining lower layers once higher ones exist.
- [[Feature learning versus noise memorization]] — the analysis that follows through training how much each neuron grows along the signal and along the noise of single examples, and what decides which of the two wins.

## Structure of learned representations

- [[Neural collapse]] — late in training, the last-layer features of each class collapse onto the vertices of a symmetric simplex.
- [[Representational similarity]] — measuring whether different networks learn the same representations, and the evidence that they converge.
- [[Platonic representation hypothesis]] — the conjecture that models trained on different data and modalities converge to a shared representation.
- [[Linear representation hypothesis]] — the claim that concepts are encoded as directions in activation space.
- [[Superposition]] — networks represent more features than they have dimensions by using almost-orthogonal directions.
- [[Dimensional collapse]] — representations that occupy only a low-dimensional subspace of the space available.
- [[Low-rank bias]] — trained weight matrices and representations tend to have low effective rank.
- [[Information bottleneck]] — the proposal that layers compress away input information irrelevant to the label, and the dispute over whether they do.
- [[Identifiability of learned representations]] — when the data determine a learned representation up to a simple transformation.
- [[Word embeddings as matrix factorization]] — word2vec-style objectives factorize a matrix of shifted pointwise mutual information.
- [[Manifold capacity]] — how many object manifolds a linear readout can separate, as a measure of the geometry of a representation.
- [[Effective dimension of representations]] — how many directions a representation uses, measured by the decay of its spectrum, and what that predicts about robustness and transfer.
- [[Causal representation learning]] — recovering the causal variables behind observations, and the interventions or structure that make them identifiable.
- [[Learned equivariance]] — when and how a network learns a symmetry of the data that its architecture does not impose.
- [[Disentangled representations]] — representations in which each coordinate follows one factor of variation of the data, and why they cannot be identified without assumptions on the data or the model.
- [[Model stitching]] — joining the lower layers of one network to the upper layers of another by a simple map, as a test of whether the two represent the same things.

## Subnetworks and circuits

- [[Lottery ticket hypothesis]] — dense networks contain sparse subnetworks that train to full accuracy from their original initialization.
- [[Circuits and mechanistic interpretability]] — reverse-engineering the algorithms inside trained networks, as an empirical source of facts for theory.
- [[Sparse dictionary learning]] — recovering an overcomplete set of directions from their sparse combinations, the model behind sparse autoencoders.

## Learning signals

- [[Contrastive learning theory]] — why pulling augmented views together and pushing others apart yields features that are useful downstream.
- [[Non-contrastive self-supervised learning]] — how methods with no negative examples avoid collapsing to a constant.
- [[Knowledge distillation]] — why training on a teacher's outputs transfers more than the labels do.
- [[Deep ensembles]] — why independently trained networks disagree usefully, and what that says about the solutions found.
- [[Curriculum learning]] — ordering the training examples from easy to hard, and when that provably helps.
- [[Algorithmic alignment]] — a network learns a reasoning task from fewer samples when its structure matches the steps of the algorithm.
- [[Masked prediction theory]] — why reconstructing hidden parts of the input yields features that transfer, in models where this can be analysed.
- [[Multimodal contrastive learning]] — what aligning the representations of two modalities learns, and why the result transfers without labels.
- [[Greedy layerwise training]] — training a deep network one layer at a time, and what it keeps or loses against training all layers together.
