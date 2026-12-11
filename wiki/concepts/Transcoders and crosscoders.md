---
type: concept
summary: Sparse dictionaries that replace a layer's computation instead of reconstructing its input, and dictionaries shared across layers or models.
home: "[[Interpretability]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A transcoder is a sparse dictionary trained to reproduce the output of an MLP sublayer from its input, so that the sublayer becomes a sparse linear map between features; a crosscoder is one dictionary trained on several layers or models at once, so that a feature that persists across them is a single feature.

A [[Sparse autoencoders|sparse autoencoder]] learns a dictionary that reconstructs the activations of one layer. That is enough to name the directions a layer represents, but not to say how a layer computes: a feature of the later layer is a dense combination of neurons, each behind its own nonlinearity, so an edge between two features has to pass through the whole sublayer ([[dunefsky2024transcoders]], Section 1). A **transcoder** avoids this by learning a dictionary whose input is the sublayer's input and whose output is the sublayer's output: the sublayer is replaced by a wide, sparsely activating layer, and the connection between a feature before it and a feature after it becomes a number computed from the weights ([[dunefsky2024transcoders]], Section 3). A **crosscoder** applies the same idea across layers, or across models: one encoder reads the activations of several layers and one decoder for each reconstructs them, so a feature that is present in many layers, or in two versions of a model, is one feature rather than one per layer ([[Lindsey et al. 2024]], Section 2).

The two ideas answer different questions. A transcoder answers how one sublayer transforms its input, and gives a replacement model in which circuits through MLPs can be traced feature by feature ([[dunefsky2024transcoders]], Section 3). A crosscoder answers where a feature lives, and whether another model has it, which is what a comparison of a base model with its finetuned version needs ([[Lindsey et al. 2024]], Section 4.3). The **cross-layer transcoder** combines the two: it reads at one layer and writes to the MLP outputs of that and every later layer, and it is the dictionary of the replacement model that the attribution graphs of [[Ameisen et al. 2025]] are built from ([[Ameisen et al. 2025]], Introduction).

## Intuition

Take one MLP sublayer and a feature after it. A sparse autoencoder on the sublayer's output gives a dictionary and a sparse code for each output vector, but the code of the input is a different dictionary, and the path from a feature of the input to a feature of the output runs through the sublayer's nonlinearity. Its derivative changes from one input to the next, so the strength of that connection is not a property of the weights alone ([[dunefsky2024transcoders]], Section 3.2). A transcoder learns a dictionary whose encoder reads the sublayer's input and whose decoder writes its output; then the later feature's encoder vector reads the earlier feature's decoder vector directly, and the inner product of the two is the same for every input.

A crosscoder makes the same move along a different axis. The residual stream is linear, so a transformer can be drawn as layers that read and write to a shared stream, and a feature can be represented jointly by several of them. If dictionary learning is applied to all the layers at once, with one code shared among them, then a feature that appears at layer 3 and again at layer 9 is a single row of the dictionary with a decoder in each layer, and the circuit that carries it does not repeat the same edge at every layer ([[Lindsey et al. 2024]], Sections 1.1 and 1.2).

The cost is that the dictionary is an approximation. A transcoder reproduces the sublayer's output up to a reconstruction error, and a feature that a crosscoder shares across layers can be a correlation that the model produces by another mechanism, so the causal graph the crosscoder implies need not be the model's ([[Lindsey et al. 2024]], Section 5.2).

## The smallest model that shows it

The crosscoder source gives a three-feature example. Features 1 and 2 are present by layer $L$, an "and" of them forms feature 3 through the MLPs of layers $L+2$ and $L+3$, and all three persist in layer $L+4$. A sparse autoencoder on each layer produces 13 features, one for each feature at each layer where it is present, and a causal graph whose arrows are mostly a feature causing itself in the next layer, with two more for each stage at which feature 3 is computed. A dictionary shared across the layers produces three features and a simple causal graph ([[Lindsey et al. 2024]], Section 1.2).

The transcoder's smallest case is one sublayer and one feature. Write the sublayer's output as a sum of decoder vectors weighted by feature activations; then a feature of a later layer reads that sum through its encoder vector, and its contribution is the activation times the inner product of the two vectors. That is [[Transcoder feature attributions factor into an activation and a weight]], and it is exact in the replacement model in which the transcoder stands in for the sublayer.

## Formal statement

The three objects are definitions. A [[Transcoder]] is a one-hidden-layer network trained to reproduce an MLP sublayer's output with an $\ell_1$ penalty on its features.

![[Transcoder]]

A [[Crosscoder]] generalizes it to several layers, or models, with one code and a decoder for each.

![[Crosscoder]]

A [[Cross-layer transcoder]] is the variant in which each feature reads at one layer and writes to the MLP outputs of that layer and all later ones.

![[Cross-layer transcoder]]

The reason a transcoder is useful for circuits is that its attributions factorize.

![[Transcoder feature attributions factor into an activation and a weight]]

The evidence that the dictionaries are as usable as the autoencoders they replace comes from comparisons on trained language models. The first is between a transcoder and a sparse autoencoder on the same sublayer.

![[Transcoders match sparse autoencoders on sparsity, faithfulness and interpretability]]

The second is between a crosscoder and one autoencoder per layer.

![[Crosscoders decompose a model's activations less redundantly than per-layer sparse autoencoders]]

The application that a crosscoder makes possible is a comparison of two models with a shared dictionary.

![[A crosscoder separates shared and model-specific features of a base model and its finetuned version]]

A cross-layer transcoder goes further and replaces the MLPs of a whole model, which is what an attribution graph is traced through.

![[A cross-layer transcoder reproduces the model's next token on half of the prompts tested]]

Its advantage in a graph is that a repeated computation becomes one node.

![[A cross-layer transcoder collapses a chain of repeated features into one and shortens the attribution path]]

## Evidence and limits

The comparisons are all empirical, and each is on particular models. The transcoder comparison is on GPT-2 small, Pythia-410M and Pythia-1.4B, with one learning rate chosen for the transcoders and used for both methods, and its interpretability measure is a human judgement of 50 features from one layer ([[dunefsky2024transcoders]], Section 4.2). The crosscoder comparison is on one 18-layer model whose corpus and training the source does not report ([[Lindsey et al. 2024]], Section 3.1), and the note describes itself as a research update rather than a full paper ([[Lindsey et al. 2024]], the note's opening). The model diffing experiment is on one pair of models and the source says most of the model-specific features it finds are not immediately interpretable ([[Lindsey et al. 2024]], Section 4.3).

The cross-layer transcoder reproduces the model's most likely next token on half of the prompts tested, and the source is explicit that a replacement model can use different mechanisms from the model it replaces; the same paper reports perturbation experiments that are generally but not always consistent with its graphs ([[Ameisen et al. 2025]], Sections "From Cross-Layer Transcoder to Replacement Model" and "Evaluating Mechanistic Faithfulness"). The Zagreb example in [[A cross-layer transcoder collapses a chain of repeated features into one and shortens the attribution path]] is the clearest case: the cross-layer transcoder shortens the path by collapsing a set of Copenhagen features down to layer 1, and the source says that the mutually reinforcing chain of Copenhagen and Denmark features they start is invisible in its graph, which, to the extent that chain is also present in the underlying model, is an example of a cross-layer transcoder being mechanistically unfaithful ([[Ameisen et al. 2025]], Section "Attribution Graph Evaluation").

The sources are explicit about what their dictionaries do not establish. The reconstruction is not exact, and the sparsity coefficient is a hyperparameter of each dictionary ([[Transcoder]], [[Crosscoder]]). The crosscoder source warns that the causal graph a crosscoder implies may differ from the mechanism actually used by the model, even when the two predict the same activations at every layer ([[Lindsey et al. 2024]], Section 5.2). The cross-layer transcoder source lists among its limitations that features often sit at the wrong level of abstraction, that reconstruction errors leave part of the model's computation hidden, and that it cannot be sure its replacement uses the same mechanisms as the MLP rather than something highly correlated with the MLP's outputs ([[Ameisen et al. 2025]], Section "Limitations").

No figure of this wiki plots a transcoder or a crosscoder, so this page shows none.

## Relation to other ideas

The parent method is the [[Sparse autoencoders|sparse autoencoder]], and the learning problem behind all three is [[Sparse dictionary learning]]: an overcomplete set of directions recovered from sparse combinations. The reason a dictionary is needed at all is [[Superposition]]: a layer is thought to represent more features than it has dimensions, which is one reason its neurons are polysemantic and a feature is a direction rather than a unit ([[Ameisen et al. 2025]], Introduction).

A transcoder turns a sublayer into a sparse linear map, which is what makes [[Attribution graphs]] and the [[Transformer circuits framework]] able to trace a path through MLPs without passing through dense neuron combinations; the cross-layer transcoder is the dictionary that the circuit-tracing work uses, because its features bridge over the MLP nonlinearities ([[Ameisen et al. 2025]], Introduction).

The limits of every dictionary method apply here: [[Feature splitting and absorption]] describes how a larger dictionary splits one feature into several and how a general feature can be absorbed into specific ones, and [[Evaluating sparse autoencoders]] is about what reconstruction, sparsity and interpretability scores do and do not measure. A shared feature is one with a decoder in each of two models, and the crosscoder source reports that the shared features' decoder vectors are highly aligned in the two models it compares ([[Lindsey et al. 2024]], Section 4.3); the [[Linear representation hypothesis]], on which a concept is a direction in a model's representation space, is what would lead one to expect a shared concept to appear as one direction in each.
