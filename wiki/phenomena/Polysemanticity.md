---
type: phenomenon
summary: "Single neurons respond to several unrelated features."
home: "[[Interpretability]]"
prerequisites: ["[[Superposition]]"]
frameworks: []
models: []
status: established
review: draft
---

> [!claim]
> In trained networks, individual neurons respond to several unrelated features at once.

**Polysemanticity** is the observation that the units of a trained network do not each correspond to one interpretable feature: a single neuron fires for a dog snout in some images and for a car wheel in others. The term is Olah et al.'s; [[elhage2022superposition]] call it "a puzzling phenomenon known as 'polysemanticity'", gave toy models in which it arises and can be computed, and proposed [[Superposition|superposition]] as its explanation: a network with more features than dimensions stores the features in almost-orthogonal directions, so one direction carries several features and one neuron reads several. [[scherlis2022polysemanticity]] analyse the same phenomenon through the [[Feature capacity|capacity]] each feature consumes, and [[lecomte2023causes]] show that it can also arise without any shortage of neurons, from the training process itself. It matters for interpretability because enumerating the neurons of a model then does not enumerate the features it represents.

## The phenomenon

Polysemanticity is an observation about trained networks: in models studied in the original circuits work, and especially in large language models, neurons that respond to a mixture of unrelated inputs are common, and neurons that map cleanly to one feature are the exception ([[elhage2022superposition]], "Introduction"). In the toy models the paper trains, the observation is reproduced and can be stated as a finding. In an autoencoder whose hidden layer of ReLU units gives the model a privileged basis, as the features become sparser the neurons shift from monosemantic to polysemantic, and both kinds coexist in the same model ([[elhage2022superposition]], "Superposition in a Privileged Basis").

![[Neurons shift from monosemantic to polysemantic as sparsity increases in a ReLU hidden layer model]]

The paper reports the same mixture in real networks: some neurons are cleanly interpretable and some polysemantic, often in the same layer; the fraction of polysemantic neurons in InceptionV1 grows with depth, which the paper offers as one natural explanation because the features higher up are rarer and sparser; and neurons in the first MLP layer of transformer language models are often extremely polysemantic ([[elhage2022superposition]], "To What Extent Does Superposition Exist in Real Models?").

Polysemanticity is also a statement about the optimal representation, not only about what training finds. In a two-layer model with quadratic activations and independent features, the capacity allocation that minimizes the expected loss represents a feature polysemantically when its importance lies between two multiples of one multiplier: features outside that band are ignored or get a dimension of their own. For kurtosis at most three the paper shows from the concavity of the loss that every feature is either ignored or fully represented, and that the ones represented are the most important ([[scherlis2022polysemanticity]], Sections 3.4 and 3.5.1).

![[A feature is represented polysemantically when its importance lies between two multiples of the capacity multiplier]]

## The smallest model that shows it

The paper computes the transition exactly in a model with two features and one dimension. The model computes $e = Ex$ and $\hat x = \varphi(E^\top e + \nu)$, where $\varphi$ is the ReLU activation. With $E = (1, 0)$ it ignores the second feature; with $E = (0, 1)$ it ignores the first; with $E = (1, -1)$ it stores both in an antipodal pair. The antipodal solution recovers each feature when it is active but not their sum, and the output ReLU removes the negative interference when only one feature is active. The paper computes the expected loss of each configuration and compares them as the importance of the second feature and the sparsity vary, finding a first-order phase change between them ([[elhage2022superposition]], "Superposition as a Phase Change"). The same section reports an empirical phase diagram for models with more features and dimensions, where the transitions are measured rather than proved.

> [!notation]
> - $e$ — the embedding of the feature vector, $e = Ex$.
> - $\nu$ — the output bias vector of the model.

The model that shows the neuron-level version is the ReLU hidden layer autoencoder: an autoencoder whose hidden layer passes through a ReLU, with embedding matrix $E \in \mathbb{R}^{m \times N}$, trained on [[sparse independent features]] with a common sparsity $\pi_0$ and a common importance. Because the units are basis-aligned, the stacked bar plot of $E$ reads off which neuron carries which feature, and as $\pi_0$ increases the plot changes from one feature per unit to units that mix features. The paper trains 1000 models at each sparsity and shows the one with the lowest loss ([[elhage2022superposition]], "Superposition in a Privileged Basis"). It flags a weakness of this model: the hidden layer has no computational role beyond limiting the encoding, and the model circumvents it when it can, for example by setting the hidden biases positive so that the units behave linearly.

## Explanations

The explanation the papers give is [[Superposition|superposition]]: the model has more features than dimensions, the feature directions are not all orthogonal, and a neuron that reads one direction reads a mixture of features. What fixes which features share a direction is the balance between the benefit of representing a feature and the interference it causes. Elhage et al. write the loss as a feature benefit minus an interference term, and note that the output ReLU makes negative interference free ([[elhage2022superposition]], "Mathematical Understanding"); the interference between two features is paid only when both are active, so sparsity buys down the cost of sharing a direction. Scherlis et al. make the trade-off a constrained optimization: each feature gets a [[Feature capacity|capacity]] in $[0,1]$, the capacities sum to at most the number of dimensions, and at the minimum of the loss the marginal value of capacity is equal across the features that are partly represented, above the multiplier, or below it, and the least important features are ignored entirely ([[scherlis2022polysemanticity]], Sections 2.2 and 3.4).

![[Optimal capacity allocation in a quadratic model]]

![[Feature capacity is bounded by the embedding dimension]]

The geometry of the sharing is also constrained. Every embedding matrix that uses all of its capacity is block-semi-orthogonal, and the blocks explain why features can be arranged in small independent groups: features in different blocks do not interfere, while features in the same block do ([[scherlis2022polysemanticity]], Section 4). Elhage et al. find the analogous structure as regular polytopes of feature directions: antipodal pairs, triangles and tetrahedra, at sparsity levels where all features have equal importance ([[elhage2022superposition]], "The Geometry of Superposition").

![[Every efficient embedding matrix is block-semi-orthogonal]]

A shortage of neurons is not the only cause. Lecomte et al. train a tied-weight autoencoder with $m \ge N$ hidden units, so that a monosemantic solution exists, and show that an $\ell_1$ penalty on the hidden activations, or hidden-layer noise with negative excess kurtosis, still produces polysemantic neurons: by chance some features start with their largest weight in the same unit, training then strengthens the overlap, and the number of polysemantic neurons follows the predicted asymptotic $N^2/(4m)$ in experiments with $N = 256$ ([[lecomte2023causes]], Sections 2.5 and 3). They call this incidental polysemanticity and present it as a second, non-mutually exclusive origin story.

![[Polysemanticity can arise without a shortage of neurons]]

What would tell the two explanations apart in a trained network is an experiment neither paper runs. In the paper's own toy models the incidental kind persists when neurons are added: it "can happen until the number of hidden neurons is roughly equal to the number of features squared" ([[lecomte2023causes]], Section 5). In a setting without a privileged basis, by contrast, the paper says it is "always technically feasible to get rid of superposition by simply increasing the number of neurons so that it matches the number of features" ([[lecomte2023causes]], Section 5). Whether the polysemanticity of real networks is mostly incidental or mostly necessary, and whether the two can be told apart from the final trained state or only from the trajectory of training, the paper leaves open ([[lecomte2023causes]], Section 5).

## How robust is it?

In the toy models, polysemanticity appears where the features are sparse enough: sparsity is necessary for superposition to occur, and at low sparsity the features are either ignored or get a dimension of their own ([[elhage2022superposition]], "Superposition as a Phase Change"). An $\ell_1$ penalty on the hidden activations of the ReLU output model removes superposition at the cost of a higher loss, and adversarial training reduced it, but attacks had to be as large as $80\%$ of the input norm to eliminate it fully ([[elhage2022superposition]], "Three Ways Out"). In the Scherlis et al. model, polysemanticity of the optimal allocation requires kurtosis above three, which the paper associates with sparse inputs, and their empirical phase diagrams for quadratic, ReLU and GeLU models have the same general shape in all cases, as the paper says its theoretical results predict: a sharp 0-1 transition at low kurtosis and a smoother transition with a region of superposition at high kurtosis, though the paper notes that some aspects depend on the nonlinearity ([[scherlis2022polysemanticity]], Sections 3.5 to 3.7).

Polysemanticity is not confined to storing features. In a model that must compute the absolute value of each feature through a ReLU hidden layer, the model still finds solutions that use more features than neurons and approximate the computation, with each neuron encoding a mixture ([[elhage2022superposition]], "Computation in Superposition").

![[Networks can compute in superposition]]

The paper also reports a connection to adversarial examples: in its toy model, vulnerability to attacks of bounded Euclidean norm rises sharply as superposition forms ([[elhage2022superposition]], "Relationship to Adversarial Robustness").

![[Adversarial vulnerability increases when superposition forms]]

Beyond the toy models, the evidence is that polysemantic neurons exist in real networks — the mixture of clean and polysemantic neurons in the same layer, the growth with depth in InceptionV1, the extremely polysemantic first-MLP-layer neurons of transformer language models ([[elhage2022superposition]], "To What Extent Does Superposition Exist in Real Models?"). Sparse dictionary learning has been used to look for the overcomplete directions that superposition predicts: in the residual stream of a language model, sparse autoencoders recover directions that are more interpretable than the neuron basis ([[cunningham2023sparse]], Sections 2 and 3).

![[Sparse autoencoders recover more interpretable features than the neuron basis]]

## What is not understood

The evidence is on small ReLU networks trained on synthetic data, and the authors say which of their findings they expect to generalize: they expect superposition, and the contrast between monosemantic and polysemantic neurons, to generalize more readily than the geometry and the learning dynamics, which they call much more uncertain ([[elhage2022superposition]], "Discussion"). The page shows no figure: `dlt figures` lists no figure of superposition or polysemanticity, and a figure that no cited statement illustrates would be original research, which an article cannot show.

The paper lists open questions of its own: whether there is a statistical test that catches superposition; how to control whether superposition and polysemanticity occur, for example by regularization or by changing the activation function; whether the models have closed-form solutions beyond the two-feature case; and whether superposition disappears or persists as models are scaled ([[elhage2022superposition]], "Open Questions"). It also asks how important polysemantic neurons are for understanding a model: if a fraction of a model's neurons are interpretable and the rest polysemantic, how much is understood by understanding the first ([[elhage2022superposition]], "Open Questions").

How much of the polysemanticity in trained networks is due to a shortage of neurons, and how much is incidental, is not measured by any paper cited here. Lecomte et al. ask whether the two can be distinguished from the final trained state of the model or only from the trajectory of training, and how the balance depends on the architecture and the data ([[lecomte2023causes]], Section 5). Scherlis et al. observe that which block structure an embedding reaches may depend on the architecture, and suggest that this could be a way to control the extent of polysemanticity, but do not test it ([[scherlis2022polysemanticity]], Sections 4.6 and 5).

### Under which conditions

| Statement | How it is known | Data | Objective |
| --- | --- | --- | --- |
| [[Neurons shift from monosemantic to polysemantic as sparsity increases in a ReLU hidden layer model]] | empirical | [[Sparse independent features]] | importance-weighted squared error |
| [[A feature is represented polysemantically when its importance lies between two multiples of the capacity multiplier]] | proved | [[Independent features with unit variance]] | squared error of the quadratic model |
| [[Polysemanticity can arise without a shortage of neurons]] | empirical | standard basis vectors, $N$ features | squared error with $\ell_1$ penalty or noise |
| [[Networks can compute in superposition]] | empirical | [[Sparse independent features]] | importance-weighted squared error |
| [[Adversarial vulnerability increases when superposition forms]] | empirical | [[Sparse independent features]] | importance-weighted squared error |
| [[Sparse autoencoders recover more interpretable features than the neuron basis]] | empirical | language-model activations | reconstruction with $\ell_1$ penalty |