---
type: hub
aliases: [Architectures of neural networks]
summary: "Theory that is specific to an architecture: what its structure assumes, enables and limits."
symbol: 'f\circ g'
---

Most results in this wiki are stated for generic networks. The pages listed here are about what changes when the architecture is fixed: the assumptions about data that a design encodes, the failure modes it has, and the analyses that exist only for it.

## Fully connected networks

- [[Multilayer perceptron]] (architecture) — the baseline architecture, to which most general theory applies.

## Convolutional networks

- [[Convolutional networks]] (architecture) — theory specific to networks with local, shared filters.
- [[Inductive bias of convolution]] — locality and weight sharing reduce the samples needed on tasks with matching structure.
- [[Scattering transform]] — a fixed, mathematically analysed cascade of wavelets with the invariances of a convolutional network.
- [[Convolutional kernels]] — the kernels obtained from infinitely wide convolutional networks.

## Residual and recurrent networks

- [[Residual connections]] — why skip connections make very deep networks trainable.
- [[Neural ODEs]] — residual networks as discretizations of a continuous-depth flow.
- [[Recurrent networks]] (architecture) — theory specific to networks that reuse their weights across time.
- [[Chaos in recurrent networks]] — random recurrent networks undergo a transition to chaotic dynamics as the weight scale grows.
- [[Computational power of recurrent networks]] — recurrent networks as automata and, with idealized precision, as Turing machines.
- [[Deep equilibrium models]] — networks defined by the fixed point of one layer, an infinitely deep network with tied weights.
- [[State space models]] (architecture) — sequence layers defined by a linear recurrence on a hidden state, from structured initializations for long memory to input-dependent selection.
- [[Hypernetworks]] (architecture) — networks whose weights are the output of another network.

## Transformers

- [[Transformers]] (architecture) — theory specific to attention-based sequence models.
- [[Attention mechanism]] — attention as kernel smoothing, as retrieval from an associative memory and as learned routing of information.
- [[Expressivity of transformers]] — universality for sequence-to-sequence maps, and the limits set by depth, precision and circuit complexity.
- [[Rank collapse in transformers]] — without skip connections and feed-forward layers, stacked attention drives the token representations towards rank one.
- [[Token dynamics as interacting particles]] — tokens passing through layers behave as particles that attract one another and form clusters.
- [[Training dynamics of attention]] — how attention weights concentrate on informative tokens during training.
- [[Positional encoding]] — how order information enters, and its effect on what can be expressed and extrapolated.
- [[In-context learning]] — a trained sequence model learns a new task from examples in its input, with no weight updates.
- [[Induction heads]] — an attention circuit that completes repeated patterns, whose formation coincides with a jump in in-context ability.
- [[Length generalization]] — when a sequence model trained on short inputs extrapolates to longer ones.

## Graph and equivariant networks

- [[Graph neural networks]] (architecture) — theory specific to message passing on graphs.
- [[Expressivity of graph neural networks]] — message passing distinguishes graphs no better than the Weisfeiler-Leman test.
- [[Oversmoothing]] — node representations become indistinguishable as message-passing layers are stacked.
- [[Oversquashing]] — information from distant nodes is compressed through bottlenecks in the graph.
- [[Equivariant networks]] (architecture) — architectures constrained to respect a symmetry group.
- [[Universality of invariant and equivariant networks]] — which symmetric functions an architecture that respects a symmetry can represent.
- [[Sample complexity of invariance]] — how much data a built-in symmetry saves.
- [[Data augmentation theory]] — augmentation as approximate invariance and as regularization.
- [[Permutation-invariant networks]] (architecture) — networks on sets: the decomposition into a sum over elements, and the latent dimension that it needs.

## Generative models

- [[Diffusion models]] (architecture) — theory specific to models that generate by reversing a noising process.
- [[Score matching]] — learning the gradient of the log-density from samples.
- [[Sampling guarantees for diffusion models]] — an accurate score implies an accurate sampler, under weak assumptions on the data.
- [[Generalization and memorization in diffusion models]] — when a diffusion model reproduces its training set and when it generates new samples.
- [[Generative adversarial networks]] (architecture) — min-max training, its instabilities, and what the discriminator's capacity implies for what is learned.
- [[Variational autoencoders]] (architecture) — the evidence lower bound and posterior collapse.
- [[Next-token prediction]] — what the autoregressive objective forces a model to learn.
- [[Weight tying]] — sharing the input embedding of a language model with its output layer, and what the sharing changes in training and in the learned embeddings.
- [[Normalizing flows]] — invertible networks whose likelihood is exact by the change-of-variables formula.
- [[Flow matching]] — generative models trained to regress a velocity field that carries noise to data.
- [[Energy-based models]] (architecture) — a density defined up to its normalizing constant by a network, and the training methods that avoid computing the constant.
- [[Classifier-free guidance]] — combining the conditional and the unconditional score to sharpen samples, and which distribution the guided sampler draws from.

## Functions, fields and operators

- [[Implicit neural representations]] (architecture) — a network as a function of coordinates that stores one signal, and the role of periodic activations and of input encodings.
- [[Physics-informed neural networks]] (architecture) — fitting the residual of a differential equation: why training is hard, and the analyses by kernel and by spectrum.
- [[Neural operators]] (architecture) — networks that map functions to functions independently of the grid on which the functions are sampled, and their universal approximation.
