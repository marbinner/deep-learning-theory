---
type: concept
summary: "How a network computes with more features than it has neurons, and what that costs in interference."
home: "[[Interpretability]]"
prerequisites: ["[[Superposition]]"]
frameworks: []
models: ["[[Toy model of superposition]]"]
architectures: ["[[Multilayer perceptron]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A network can compute more features than it has neurons by writing them in directions that overlap, and the price of doing so is interference: about the square root of the number of computed features is the fewest neurons that a parameter-driven algorithm with square weight matrices and a constant number of bits per parameter needs, up to logarithmic factors.

**Computation in superposition** is what a layer does when the number of features it produces is larger than the number of its neurons. It is the second half of the superposition story. [[Superposition]] says that a layer can *store* more features than it has dimensions; computation asks whether a later layer can *use* them, and produce new features from them, without first unfolding them into a neuron per feature. The question matters for interpretability because a network that computes in superposition has no layer at which the features are laid out one per neuron, so a circuit cannot be read off the weights by enumerating neurons. It also matters for theory, because the answer is not the one that storage suggests: storing many features can be almost free, and computing with them cannot.

## Intuition

A layer that only carries features through can afford almost orthogonal directions for as many features as it likes: a read-off of one feature picks up the others, but with sparse features the others are few, so the error is small. A layer that computes is in a harder position. To compute a new feature it must first read the old ones, and a read-off of one feature from a mixture also picks up every other feature that is active at the same time. Those extra terms are the interference, and they are what the computation has to remove.

Sparsity is what makes the interference small: if at most $s$ of the $N$ features are on, then a read-off of one of them sees at most $s-1$ others. The construction that [[A single-layer ReLU network computes all pairwise ANDs of sparse features in superposition]] analyses uses this in a simple way. Each neuron reads a random subset of the features and fires when at least two of them are on, so its preactivation is the conjunction of some pair plus the other active features of its subset, summed. The conjunction of a given pair is then recovered by averaging the neurons that read both of its features: the true term is present in every one of them, and the interference terms are present in few. Averaging many neurons is what turns a per-neuron error into an arbitrarily small one.

The price is a width. Each feature has to be read by enough neurons for the average to concentrate, and each pair by enough neurons for the average to exist; when the inputs are themselves in superposition, the read-off of the inputs adds an error of its own, and tracking it gives a width of order the square root of the number of features, times powers of the logarithm. That is the content of the theorem below; in the parameter-driven model with square weight matrices, the lower bound says that no construction of that kind does much better.

## The smallest model that shows it

The model in which the paper observes computation in superposition is the absolute-value model of [[elhage2022superposition]]. Its features are independent and sparse, each nonzero value uniform on an interval, and the target is the absolute value of every feature. The model has a hidden layer that it must use: without the hidden nonlinearity the model could not compute absolute value.

Without superposition the computation is transparent. The identity $\lvert x \rvert = \varphi(x) + \varphi(-x)$, with $\varphi$ the rectified linear unit, gives each feature two neurons, a positive side and a negative side, and the output layer adds them. The paper trains the model with $N = 100$ features and $m = 40$ hidden units, so there are fewer neurons than the two per feature that this construction needs, and varies the sparsity.

![[Networks can compute in superposition]]

In the dense regime the model does what the construction says: each neuron carries one feature, and the feature values can be read off the activations. As the features become sparse the model keeps computing absolute value with fewer than two neurons per feature. Many neurons then still encode a single feature and a subset of them is highly polysemantic ([[elhage2022superposition]], "Computation in Superposition").

The paper also describes the mechanism in one of its models, which it calls asymmetric superposition. Two features are stored with unequal magnitudes and reciprocal output weights, so that one of them interferes with the other but not the reverse. A second neuron inhibits the feature in the case where the interference would have been positive, which turns a large positive error into a negative one; the output rectifier then removes it. The interference that superposition creates is thus not merely tolerated: a neuron is spent on converting it into a form that the output rectifier removes.

## Formal statement

The formal work makes "computes" precise. The definition below says what it is for a layer to compute more features than it has neurons.

![[Computation in superposition (definition)]]

A statement about computation in superposition needs a sense in which a feature is present in a layer's activations that a later layer can use. The paper whose theorems this page states uses the strictest of the three senses it compares: one fixed read-off vector per feature, with an error bound that holds on every input rather than on average.

![[Linear representation with bounded interference]]

The task that the theorems analyse is one of the simplest that computes new features rather than carrying them through: the conjunction of every pair of the inputs.

![[Universal AND circuit]]

The first theorem says that one layer of a rectified network can compute all of those conjunctions, with the inputs themselves in superposition and with far fewer neurons than conjunctions.

![[A single-layer ReLU network computes all pairwise ANDs of sparse features in superposition]]

The theorem is an existence statement about weights, and it is worth being clear about what that does and does not say. It says that there are weights at which the layer computes every pairwise conjunction up to any accuracy, with a width of order $\sqrt{N}$. It does not say that gradient descent finds those weights, and the paper does not claim that it does. What the paper does show is that a randomly initialised network that is wide enough already represents the conjunctions on $s$-sparse inputs, outside negligible probability, so a network needs no special weights for them to be present; whether training reaches the construction is a separate question.

The theorem below is about a different model: it bounds from below the length of the parameter description that a parameter-driven algorithm needs in order to compute the conjunctions.

![[Computing features in superposition needs a parameter description that grows with the number of features]]

Within that model the bound is nearly tight: [[adler2024complexity]] constructs a network with of order $\sqrt{Q}\log Q$ neurons for the same task, against the $\Omega(\sqrt{Q\log Q})$ of the theorem. The gap between storing and computing is therefore exponential. A layer with $m$ neurons can hold as many as $2^{O(m)}$ features in almost orthogonal directions, but it can compute only polynomially many of them.

## Evidence and limits

The empirical evidence is one small model. The absolute-value experiment is a ReLU network with one hidden layer, trained on synthetic sparse features with importances that decay geometrically ([[elhage2022superposition]], "Computation in Superposition"). It shows that a trained network finds a computation in superposition in that setting. The paper says that it expects superposition and the contrast between monosemantic and polysemantic neurons to generalize to real networks, and that its geometry and learning-dynamics results are much more uncertain ([[elhage2022superposition]], "Discussion").

The theorems are about a different setting from the experiment, and the difference is part of the content. The theorems are about Boolean features with a hard limit on how many are active, and they are asymptotic: they say what happens for a large number of features, with the sparsity limit and the accuracy held fixed. The experiment is about continuous feature values with a probability of being zero, at $100$ features. Neither source states a theorem that covers the other's setting, and this page does not claim that they are the same phenomenon.

Both papers state their limits. The construction of [[A single-layer ReLU network computes all pairwise ANDs of sparse features in superposition]] is analysed for one layer; [[hanni2024mathematical]] also gives a construction for deep networks, which this page does not state. The theorem is a construction, not a learning result. The lower bound of [[Computing features in superposition needs a parameter description that grows with the number of features]] is information-theoretic and applies to any architecture, but it is stated for Boolean features, for ordered outputs, and, for the step from the length of the description to the number of neurons, for networks with square weight matrices and a constant number of bits per parameter; the paper says its sharpest bounds may overstate the constraint for unordered tasks.

What neither source shows is the step that would connect the two. No statement here says that a network trained on a task computes with the constructions of the theorems, or that the lower bound is attained by a trained network. The theorems bound what is possible and the experiment shows one case of what happens; this page states no result that connects the two.

## Relation to other ideas

Computation in superposition is the counterpart of [[Superposition]] in storage, and the two are often confused. Storage is a statement about the activations of one layer; computation is a statement about what a layer produces. A network can be in the first situation everywhere and never in the second.

The bound bears on [[Polysemanticity]]. [[adler2024complexity]] notes that a network which computes in superposition must use polysemantic representations: if a layer computes $Q$ features with $m < Q$ neurons, then the neurons participate in the representation of more than one feature. The bound also sets a limit on what a dictionary of features can be expected to recover. An overcomplete dictionary can describe a layer's activations, but in that model the number of features that the layer computes is bounded by the square of its width, up to a logarithm, however many directions a dictionary has.

For [[Circuits and mechanistic interpretability]] this is a difficulty. [[elhage2022superposition]] observes that the circuit analysis done so far was possible because the weights connected neurons that were not polysemantic, and that superposition means a cosine similarity between two activations has the potential to be misleading, because unrelated features start to be embedded with positive dot products. The [[Linear representation hypothesis]] is the assumption that makes this search well posed: features are directions, and a computation is a map between them.

The lower bound is also a statement about the capacity of a model, and it sits beside empirical scaling laws rather than replacing them: it bounds the number of features that a network of a given size can compute, and says nothing about how many it does compute after training.
