---
type: model
summary: "The small ReLU autoencoders of Elhage et al., in which sparse features are stored in more dimensions than the model has, and the geometry of that storage can be seen directly."
home: "[[Model systems]]"
prerequisites: ["[[Linear representation hypothesis]]"]
frameworks: []
models: []
explains: ["[[Superposition]]"]
review: draft
---

> [!claim]
> The **toy model of superposition** is a small autoencoder that embeds $N$ sparse features in $m$ dimensions and reconstructs them through one rectified activation, and it is tractable because its whole state is the embedding matrix $E$: with dense features it does what a linear model does and represents at most $m$ features, and as the features become sparse it represents more than $m$ by giving their directions non-orthogonal, in configurations whose geometry can be read off $E^\top E$ ([[elhage2022superposition]], "Experiment Setup" and "Basic Results").

The toy model of superposition is the model in which [[elhage2022superposition]] demonstrated [[Superposition]]: a network with more features than dimensions that stores the extra features by letting their directions overlap, paying for it with interference that the output rectifier filters. It matters for the theory of interpretability because it is a setting in which the phenomenon occurs and can be studied exactly: the whole state of the model is its embedding matrix, the geometry of the stored features is visible in that matrix, and the transition between storing a feature and ignoring it can be computed in closed form for two features in one dimension. The model matters beyond the paper that built it: [[cunningham2023sparse]] build on the superposition hypothesis to recover the features of a trained language model, and [[adler2024complexity]] proves lower bounds on what computing features in superposition costs, in a model of its own.

## Definition

![[Toy model of superposition (definition)]]

The variants differ in whether there is an activation at the output, in whether the hidden units are neurons in a privileged basis, and — for the absolute-value model — in whether the two maps are tied and in the data and the target. The linear model is the baseline that shows what the activation changes: it performs the equivalent of principal component analysis and never represents more features than it has dimensions. The ReLU output model is the same map with the rectified activation added, and it is the variant in which superposition first appears. The ReLU hidden layer model gives the hidden units a privileged basis, so that its neurons can be read as units that carry features; the absolute-value model removes the tied read-out so that the hidden layer must be used, which turns the model into one that computes rather than stores.

The setting of the experiments is one condition that all the statements below can share:

![[Superposition with a ReLU output model]]

The features are independent; each is zero with a fixed probability and otherwise uniform on an interval, and each carries an importance that weights its squared error in the loss. Sparsity is what makes the model interesting: sparse features rarely activate to interfere with each other, and non-linear activation functions create opportunities to filter out small amounts of noise ([[elhage2022superposition]], "The Superposition Hypothesis"); in the 1-sparse case the rectifier makes negative interference free ([[elhage2022superposition]], "Mathematical Understanding").

## Why theory uses it

- **The whole state of the model is one matrix, and its geometry is visible.** In the ReLU output model the direction of feature $i$ is the column $E_{\cdot,i}$ of the embedding, and the overlap of two features is the inner product of their columns. The paper visualizes the trained model through $E^\top E$ and through the norm of each embedding column, which tells whether a feature is represented at all, and through the projection of the other features onto each direction, which tells whether a feature shares its dimension with others ([[elhage2022superposition]], "Basic Results"). A phenomenon that in a real network is inferred from activations is here a property of a matrix that can be written down.

- **The trade-off has a closed form in the smallest case.** With two features and one dimension, and the first feature's importance fixed at $1.0$, there are three natural configurations: ignore the second feature, ignore the first, or store both in an antipodal pair. The paper computes the expected loss of each in closed form as a function of the importance of the second feature relative to the first and of the sparsity. As these vary, the optimal configuration changes: in the theoretical model the loss functions of the configurations cross, which makes the derivative of the optimal loss discontinuous, and the paper calls this a first-order phase change.

![[Superposition in a two-feature one-dimension model is a first-order phase change]]

- **The loss decomposes by sparsity, and the decomposition says why sparsity helps.** The expected loss splits into a term for each sparsity pattern; grouping the patterns by the number of active features, the term for a one-sparse input is the loss on a single active feature, and it dominates as the sparsity grows. The paper reads it as a balance of two forces: the benefit of representing a feature, which is constant when the importances are uniform, and the interference between the features that share a direction. The rectifier makes negative interference free in the one-sparse term, and a negative bias converts small positive interference into negative interference, which is why the solutions the paper finds prefer negative interference ([[elhage2022superposition]], "Mathematical Understanding").

- **It reproduces polysemantic neurons from a shortage of dimensions.** In the ReLU hidden layer model the hidden units are neurons, and the paper finds both monosemantic neurons, each carrying one feature, and polysemantic ones, each carrying several; which of the two a regime produces depends on the sparsity, and both can occur in the same model ([[elhage2022superposition]], "Superposition in a Privileged Basis"). This is the property that makes the model a candidate explanation for the polysemantic neurons observed in real networks.

- **It connects superposition to a classical problem.** Under uniform importances, with a fixed number of features whose embedding columns have norm one and the rest zero, and with a zero bias, the interference term of the loss is a packing problem for points on a sphere with an unusual energy, which the paper relates to the Thomson problem; the configurations the trained models find are then the vertices of uniform polytopes ([[elhage2022superposition]], "Mathematical Understanding" and "The Geometry of Superposition").

## What it reproduces

**Superposition as sparsity increases.** The paper trains the ReLU output model with $N = 20$ features and $m = 5$ dimensions and importances $\iota_i = 0.7^i$, and varies the sparsity. With dense features the model represents the five most important features with orthogonal directions, as the linear model does. As the sparsity increases it represents more than five features by making their directions non-orthogonal, starting with the least important features and gradually affecting the most important ones; the first configuration is an antipodal pair, in which one feature's direction is the negative of another's, and the model moves to other configurations as it represents more features. The paper reports qualitatively similar results for $N = 80$ and $m = 20$, with the importances raised to $\iota_i = 0.9^i$ to account for having more features ([[elhage2022superposition]], "Basic Results").

![[Sparse features are stored in superposition in a ReLU output model]]

**The geometry of uniform superposition.** When all features have the same importance and the same sparsity, the fraction of a dimension that each feature occupies does not vary continuously with the sparsity. It clusters at a few values: $1/2$, the value of two equal-length features in an antipodal pair; $2/3$, of an equilateral triangle; $3/4$, of a tetrahedron; $2/5$, of a pentagon; and $3/8$, of a square antiprism. The paper reports this for $N = 400$ features and $m = 30$ dimensions, and says that the number of features does not matter as long as it is much larger than the number of dimensions, and that doubling the dimensions doubles the number of features learned, leaving the fractions unchanged ([[elhage2022superposition]], "The Geometry of Superposition").

![[Feature dimensionality clusters at fractions of a dimension]]

**A phase change between storing and ignoring a feature.** In the two-feature one-dimension model the optimal configuration jumps as the importance of the second feature or the sparsity crosses a boundary, and the derivative of the optimal loss is discontinuous there. The paper measures the same transition empirically in models with more features and dimensions, and extends the closed-form comparison to three features in two dimensions, where there are four natural configurations instead of three ([[elhage2022superposition]], "Superposition as a Phase Change").

**Computation in superposition.** In the absolute-value model, which must use its hidden layer to compute $\lvert x_i \rvert$ for every feature, the paper trains with $N = 100$ features, $m = 40$ hidden units and importances $\iota_i = 0.8^i$. In the dense regime each neuron carries one feature; as the features become sparse the model represents more features than it has neurons and still approximates the computation, with many neurons left monosemantic and a subset highly polysemantic ([[elhage2022superposition]], "Computation in Superposition").

![[Networks can compute in superposition]]

**Vulnerability to adversarial examples.** In a model with superposition the end-to-end weights of a feature are no longer one-hot: the interference terms give an adversary a way to attack the most important feature. The paper measures the vulnerability of its trained models to attacks of bounded Euclidean norm and finds that it rises sharply, by more than a factor of three, as superposition forms, and that the level of vulnerability tracks the number of features per dimension ([[elhage2022superposition]], "Relationship to Adversarial Robustness").

![[Adversarial vulnerability increases when superposition forms]]

## What it leaves out

- **The findings are about the model, not about trained networks.** The models are small ReLU networks trained on synthetic data, and the authors say it is very unclear what to generalize to real networks: they expect superposition and the contrast between monosemantic and polysemantic neurons to generalize more readily than the geometry and the learning dynamics, which they call much more uncertain ([[elhage2022superposition]], "Introduction" and "Discussion"). The paper offers this consistency with the polysemanticity observed in real networks — InceptionV1 and the first MLP layer of transformer language models — as its best validation that the toy models are useful proxies ("Discussion").

- **The geometry may be an artifact of the toy setting.** The authors describe the clustering of the feature dimensionalities at the fractions of uniform polytopes as "too elegant to be true" and say there is a good chance it is at least partly idiosyncratic to the model they investigate ("The Geometry of Superposition"). The learning dynamics, the energy-level jumps of features between dimensionalities, are reported as phenomena noticed in a couple of models, without the detailed investigation the paper says they deserve ("Superposition and Learning Dynamics").

- **The closed-form analysis covers the smallest case.** The exact computation is for two features in one dimension, with three configurations; the paper lists as an open question whether the ReLU output model has a closed-form solution beyond that case, and the phase diagrams for larger models are measured rather than proved ("Superposition as a Phase Change" and "Open Questions"). The three-features-two-dimensions comparison leaves out the configuration that puts all three features in joint superposition.

- **The ReLU hidden layer model can circumvent its own activation.** The hidden layer has no role except to limit how the model encodes information, so the model will avoid using it: with a hidden bias it sets the biases positive and shifts the neurons into the linear regime, and without one it simulates a bias by averaging over many features. The paper calls this "a significant mark against studying this toy model", and introduces the absolute-value model, which must use its hidden layer, partly for this reason ("Limitations of the ReLU hidden layer toy model").

- **The training is not specified and the optimization is hard.** The paper reports the data distribution, the model and the loss, but not the optimizer, the initialization or the number of training steps for its experiments. It notes that optimizing the two-dimensional hidden space was much harder for gradient descent than the three-dimensional one, and that getting clean results required fitting each model multiple times and taking the solution with the lowest loss; for the small ReLU hidden layer models it trained a thousand models and visualized the one with the lowest loss ("A note for reimplementations" and "Superposition in a Privileged Basis").

- **The adversarial connection is an observation about the model.** The paper says it is hesitant to speculate about the extent to which superposition is responsible for adversarial examples in practice, and notes compelling theories of adversarial examples that do not reference superposition; it also reports that adversarial training reduced superposition in its model only when the attacks were made unreasonably large, at $80\%$ of the input norm ("Relationship to Adversarial Robustness").

## Relation to other ideas

- [[Superposition]] is the phenomenon the model was built to demonstrate, and every statement above is a statement about it in this model.
- [[Computation in superposition]] is the second half of the story: what a layer does when it produces more features than it has neurons. The absolute-value model of this page is the model in which [[elhage2022superposition]] demonstrated computation in superposition empirically; the theorems of that page are about a Boolean construction and a lower bound of its own.
- [[Polysemanticity]] is the property of a neuron that responds to several unrelated features, which the model reproduces from a shortage of dimensions in its ReLU hidden layer variant. [[lecomte2023causes]] show that a shortage of neurons is not the only way to produce polysemantic neurons.
- [[Sparse dictionary learning]] is one of the strategies the paper proposes for dealing with superposition after the fact, finding an overcomplete basis that describes how the features are represented; [[cunningham2023sparse]] train sparse autoencoders on a language model's residual stream under that hypothesis.
- The model is closely related to compressed sensing, which the paper discusses at length: the toy model is a sparse recovery problem that a neural network layer must solve, and the compressed sensing lower bounds can be read as an upper bound on the amount of superposition the model can achieve. The paper lists the differences: compressed sensing recovers a vector by solving an optimization problem, while the toy model must use a neural network layer; it measures sparsity by the probability that a coordinate is zero, not by the number of nonzero entries; and the embedding matrix is learned, and the model often ignores input dimensions rather than mixing them incoherently ("Compressed sensing").
