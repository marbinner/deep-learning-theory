---
type: hub
aliases: [Expressivity of neural networks]
summary: What functions can a neural network represent, and what does it cost in width, depth and parameters?
symbol: '\mathcal{F}'
---

Expressivity asks what a network *can* compute, leaving aside whether training finds it. The classical answer, universal approximation, says that almost any function is representable. The questions that remain are about cost (how many units, how deep), about which structure in a target makes it cheap, and about the gap between what is representable and what is learnable.

## Universality and approximation rates

- [[Universal approximation theorem]] — a single hidden layer with a non-polynomial activation can approximate any continuous function on a compact set.
- [[Width-bounded universal approximation]] — deep networks of fixed, small width are also universal, and the minimal width depends on the input dimension.
- [[Approximation rates]] — how fast the error falls with network size for targets of a given smoothness.
- [[Curse of dimensionality]] — without structural assumptions, the size needed for a given accuracy grows exponentially with the input dimension.
- [[Barron space]] — a class of functions that two-layer networks approximate at a rate independent of dimension.
- [[Kolmogorov-Arnold representation]] — every continuous multivariate function is a composition of sums and univariate functions, and what this does and does not imply for networks.
- [[Lipschitz constant of neural networks]] — bounds on how much the output can change with the input, the hardness of computing the constant, and what a network with a constrained constant can still represent.
- [[Score approximation by neural networks]] — how well a network can represent the score of a distribution, the approximation step in guarantees for diffusion models.
- [[Approximation of solutions of partial differential equations]] — when a network approximates the solution of a high-dimensional equation at a cost that does not grow exponentially with the dimension.

## The role of depth

- [[Depth separation]] — functions that a deep network computes compactly but a shallower one needs exponentially many units to approximate.
- [[Linear regions of ReLU networks]] — a ReLU network is piecewise linear, and the number of pieces grows very differently in the worst case and in the typical case.
- [[Compositional functions]] — targets built as hierarchies of low-dimensional functions, which deep networks approximate without the curse of dimensionality.
- [[Tensor decompositions and network expressivity]] — convolutional arithmetic circuits as tensor decompositions, where the benefit of depth becomes a statement about tensor rank.
- [[Topological complexity of decision regions]] — how the number of connected components and holes that a network can separate grows with depth and with width.
- [[Depth-to-width tradeoff in transformers]] — when depth can and cannot be traded for width in self-attention networks.
- [[Tropical geometry of ReLU networks]] — ReLU networks as tropical rational functions, and what this view gives for counting linear regions and describing decision boundaries.

## Capacity and memorization

- [[Memorization capacity]] — how many arbitrary input-label pairs a network of a given size can fit exactly.
- [[VC dimension of neural networks]] — tight bounds on the classical capacity measure in terms of the number of weights and layers.
- [[Storage capacity of the perceptron]] — the number of random patterns a single unit can store, from Cover's counting argument to Gardner's calculation.
- [[Strong lottery ticket hypothesis]] — a random network that is large enough contains a subnetwork that approximates a given target without any training.
- [[Memorization capacity of transformers]] — how many associations between sequences and labels attention layers can store, by the number of parameters.

## Structured architectures

- [[Expressivity of transformers]] — universality for sequence-to-sequence maps, and the limits set by depth, precision and circuit complexity.
- [[RASP]] — a programming language whose programs correspond to transformer computations, used to reason about what attention can express.
- [[Chain-of-thought expressivity]] — how emitting intermediate tokens enlarges the class of problems a fixed-depth transformer can solve.
- [[Expressivity of graph neural networks]] — message passing distinguishes graphs no better than the Weisfeiler-Leman test.
- [[Universality of invariant and equivariant networks]] — which symmetric functions an architecture that respects a symmetry can represent.
- [[Computational power of recurrent networks]] — recurrent networks as automata and, with idealized precision, as Turing machines.
- [[Expressivity of state space models]] — what linear recurrences and state space models can and cannot compute, compared with attention.
- [[Looped transformers]] — transformers that apply the same block repeatedly, and the algorithms they can express.
- [[Approximation theory of convolutional networks]] — approximation rates of convolutional networks and the functions they represent efficiently.
- [[Expressivity of mixture of experts]] — what sparsely gated mixtures of experts can represent that dense networks of the same compute cannot.
- [[Circuit complexity of transformers]] — the classes of Boolean circuits that bound what transformers compute.
- [[Turing completeness of transformers]] — the conditions under which transformers can simulate any computation.
- [[Expressivity of prompting]] — what a frozen model can be made to compute by the choice of its prompt or of a trained prefix.
- [[Softmax bottleneck]] — an output embedding of low dimension limits the rank of the matrix of log-probabilities that a language model can express.

## From representable to learnable

- [[Representation cost]] — the smallest parameter norm needed to represent a function, which turns weight decay into a penalty in function space.
- [[Hardness of learning neural networks]] — functions that small networks represent but that no efficient algorithm, or no gradient-based one, can learn.
- [[Identifiability of network parameters]] — when the function that a network computes determines its weights up to the known symmetries.
