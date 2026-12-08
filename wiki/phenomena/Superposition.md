---
type: phenomenon
summary: "Networks represent more features than they have dimensions by using almost-orthogonal directions."
home:
  - "[[Feature learning]]"
  - "[[Phenomena]]"
prerequisites: ["[[Linear representation hypothesis]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> A network can represent more features than it has dimensions by giving the features non-orthogonal directions, when the features are sparse enough that the interference between them is rare.

**Superposition** is a property of a [[Linear representation hypothesis|linear representation]]: each feature corresponds to a direction in activation space, and there are more features than there are directions that can be mutually orthogonal. Two features then overlap, so activating one produces a small signal in the direction of another. [[elhage2022superposition]] demonstrated the phenomenon in small ReLU networks trained on synthetic sparse features, and proposed it as an explanation for polysemantic neurons, which respond to several unrelated features. [[scherlis2022polysemanticity]] analyse the same phenomenon through the fraction of a dimension that each feature consumes. It matters for interpretability because a neuron then need not correspond to one feature: Elhage et al. argue that enumerating the neurons does not enumerate the features.

## The phenomenon

Elhage et al. train an autoencoder that projects a vector of features into fewer dimensions and reconstructs it through a ReLU at the output. The features are independent; each is zero with a fixed probability and otherwise uniform on an interval, and the loss weights each feature by its importance. With dense features the model behaves like a linear model and uses at most as many features as it has dimensions. As the features become sparse, it uses more features than dimensions, placing them in non-orthogonal directions ([[elhage2022superposition]], "Experiment Setup" and "Basic Results").

![[Sparse features are stored in superposition in a ReLU output model]]

The first configuration is an antipodal pair: two features point in opposite directions. The model uses such pairs over a range of sparsity, then moves to other configurations as it represents more features. In a model with a ReLU hidden layer, the paper also finds both monosemantic and polysemantic neurons, and a shift from the first to the second as sparsity increases ([[elhage2022superposition]], "Superposition in a Privileged Basis").

When all features have equal importance and sparsity, the fraction of a dimension that each feature occupies is not arbitrary. It clusters at a few values, each corresponding to a regular arrangement of feature directions ([[elhage2022superposition]], "The Geometry of Superposition").

![[Feature dimensionality clusters at fractions of a dimension]]

## The smallest model that shows it

The paper computes the transition exactly in a model with two features and one dimension. The model computes $e = Ex$ and $\hat x = \varphi(E^\top e + \nu)$, where $\varphi$ is the ReLU activation. With $E = (1, 0)$ it ignores the second feature; with $E = (0, 1)$ it ignores the first; with $E = (1, -1)$ it stores both in an antipodal pair. The antipodal solution recovers each feature when it is active, but it cannot recover the sum of the two. The output ReLU removes the negative interference when only one feature is active, and a negative bias can cut off small positive interference. The paper computes the expected loss for each configuration and compares them as the importance of the second feature and the sparsity vary ([[elhage2022superposition]], "Superposition as a Phase Change").

![[Superposition in a two-feature one-dimension model is a first-order phase change]]

The comparison is not a smooth trade-off. As the parameters cross a boundary, the minimizing configuration jumps and the derivative of the optimal loss is discontinuous. That is what the paper calls a first-order phase change. The same section reports an empirical phase diagram for models with more features and dimensions; the transitions there are measured rather than proved ([[elhage2022superposition]], "Superposition as a Phase Change").

## Explanations

The paper explains the result as a balance between two forces. Representing a feature reduces the loss, which favours giving every feature a direction. Representing more features than dimensions forces some directions to overlap, which creates interference and raises the loss. With dense features the interference must be paid whenever features co-occur; with sparse features it is paid rarely, and the output ReLU removes negative interference. The paper writes the loss on a one-sparse input as a sum of the feature benefit and an interference term, and notes that the ReLU makes negative interference free ([[elhage2022superposition]], "Mathematical Understanding").

Scherlis et al. make the trade-off a constrained optimization problem. Each feature gets a capacity between zero and one, the capacities sum to at most the number of dimensions, and the model allocates capacity to maximize the reduction in loss ([[scherlis2022polysemanticity]], Section 2.2).

![[Feature capacity is bounded by the embedding dimension]]

![[Optimal capacity allocation in a quadratic model]]

In the quadratic model the optimal allocation has three regimes. Features whose marginal value is below the multiplier are ignored; features whose marginal value is above it even at full capacity get a full dimension; only features between these bounds share dimensions. With kurtosis above three, which the paper associates with sparse features, there is an intermediate region; with kurtosis at most three, every feature is ignored or fully represented. The paper constructs a phase diagram from this allocation and compares it with experiments on quadratic, ReLU and GeLU models ([[scherlis2022polysemanticity]], Sections 3.5 and 3.7).

The geometry of an embedding that uses all of its capacity is also constrained ([[scherlis2022polysemanticity]], Section 4).

![[Every efficient embedding matrix is block-semi-orthogonal]]

The blocks explain why features can be arranged in small independent groups: features in different blocks do not interfere, while features in the same block do. The paper relates the block structure to the polytopes found by Elhage et al.: a small block of equal-length features is a regular polytope, while a large block is less ordered. Which block structure a model reaches depends on the model, the paper suggests; its quadratic model has one large block, while the autoencoder of Elhage et al. often has many small blocks when importances are equal ([[scherlis2022polysemanticity]], Section 4.6).

## How robust is it?

Superposition is not confined to storing features. In a model that must compute the absolute value of each feature through a ReLU hidden layer, the model still finds solutions that use more features than neurons and approximate the computation ([[elhage2022superposition]], "Computation in Superposition").

![[Networks can compute in superposition]]

The paper reports a connection between superposition and vulnerability to adversarial examples: in its toy model, vulnerability to attacks of bounded Euclidean norm rises sharply as superposition forms ([[elhage2022superposition]], "Relationship to Adversarial Robustness").

![[Adversarial vulnerability increases when superposition forms]]

Dense features suppress superposition in the toy models. An $\ell_1$ penalty on the hidden activations removes it at the cost of a higher loss, and adversarial training reduced it, but attacks had to be as large as $80\%$ of the input norm to eliminate it fully ([[elhage2022superposition]], "Three Ways Out" and "Relationship to Adversarial Robustness").

Sparse dictionary learning has been used to look for the overcomplete directions that the superposition hypothesis predicts. Cunningham et al. train sparse autoencoders on a language model's residual stream, on the hypothesis that its activations are sparse combinations of more directions than the layer has dimensions, and recover directions that are more interpretable than the neuron basis ([[cunningham2023sparse]], Sections 2 and 3).

![[Sparse autoencoders recover more interpretable features than the neuron basis]]

Polysemantic neurons can arise without a shortage of neurons. Lecomte et al. show that a shortage of neurons is not the only way to produce them ([[lecomte2023causes]], Section 2).

![[Polysemanticity can arise without a shortage of neurons]]

In their autoencoder there are at least as many hidden units as features, so a monosemantic solution exists; an $\ell_1$ penalty or hidden-layer noise can still make training choose a polysemantic one. They call this incidental polysemanticity and present it as a second, non-mutually exclusive origin story. The paper calls for work that measures how much of the polysemanticity in large networks is incidental ([[lecomte2023causes]], Section 5).

## What is not understood

The toy models are small ReLU networks trained on synthetic data, and the sparse autoencoder results are for two Pythia models and do not reconstruct their activations exactly ([[cunningham2023sparse]], "Discussion"). Elhage et al. say that it is unclear which of their findings generalize: they expect superposition and the contrast between monosemantic and polysemantic neurons to generalize more readily than the geometry and the learning dynamics ([[elhage2022superposition]], "Discussion").

The paper lists several open questions: whether there is a statistical test for superposition, how to control whether it occurs, whether the ReLU output model has a closed-form solution beyond the two-feature case, how to estimate the importance and sparsity curves of real models, and whether superposition disappears or persists as models are scaled ([[elhage2022superposition]], "Open Questions").

A second open question is how much of the polysemanticity in trained networks is due to a shortage of neurons — more features than neurons — and how much is incidental. Lecomte et al. call for work that distinguishes the two, and, in their abstract, for a quantification of the performance-polysemanticity trade-off in task-optimized networks ([[lecomte2023causes]], Section 5).
