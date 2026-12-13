---
type: path
summary: "Polysemanticity, superposition and its toy model, sparse autoencoders and attribution graphs."
prerequisites: []
review: draft
---

For a reader who trains language models and wants to know what their features are and how to find them: the observation that neurons are polysemantic, the superposition hypothesis that explains it, the toy models in which it can be computed, and the tools — sparse dictionaries, transcoders and attribution graphs — that read features and circuits off a trained model. At the end they will know where the evidence for each of these stops, and which open question asks whether the mechanisms that explain in-context learning in small models trained on synthetic tasks operate in the large language models readers train.

## Steps

1. [[Linear representation hypothesis]]: the starting assumption of the whole route, that a concept is a direction in a model's representation space, which can be read by projecting onto it and changed by adding it; the page also states the limits, the circular features of GPT-2 and Mistral 7B, of what is known.
2. [[Polysemanticity]]: the observation that motivates the question, that a single neuron of a trained network responds to several unrelated features at once, so that enumerating neurons does not enumerate features.
3. [[Superposition]]: the explanation, that a network with more features than dimensions stores them in almost-orthogonal directions, with the interference that sparsity makes rare.
4. [[Toy model of superposition]]: the solvable model in which superposition happens and can be computed — the small ReLU autoencoder whose whole state is its embedding matrix, with its phase change and the geometry of its stored features.
5. [[Computation in superposition]]: the second half of the story, how a layer computes new features from stored ones, what interference costs, and the width lower bound that says computing in superposition cannot be as cheap as storing in it.
6. [[Sparse dictionary learning]]: the classical recovery problem behind the tools — an overcomplete dictionary from sparse combinations — and what is known about it: under a bounded sparse signal model and a bound on the coherence of the reference dictionary, the $\ell_1$-penalized objective has a local minimum near the true dictionary, which is identifiability up to sign flips and permutations, while a separate worst-case hardness result shows the hard-constraint formulation is NP-hard.
7. [[Sparse autoencoders]]: that problem applied to the activations of a trained model, recovering an overcomplete dictionary of directions at production scale, and the empirical evidence that the directions are interpretable and causal.
8. [[Evaluating sparse autoencoders]]: why it is hard to know whether a dictionary is good: reconstruction, interpretability and downstream scores rank dictionaries differently, and none of them decides the question.
9. [[Feature splitting and absorption]]: the two failure modes of growing dictionaries — a feature split into finer ones, and a general feature absorbed into a more specific latent that fires in its place.
10. [[Transcoders and crosscoders]]: a transcoder is a sparse dictionary trained to reproduce an MLP sublayer's output from its input, so that a connection between features becomes a number computed from the weights; a crosscoder is one dictionary trained on several layers or models at once, whose decoders reconstruct each of them, so that a feature that persists across them is a single feature.
11. [[Circuits and mechanistic interpretability]]: the programme that reads a trained model as a program — behaviours of small transformers reverse-engineered into circuits of components, tested by ablations and knockouts rather than by inspection alone.
12. [[Transformer circuits framework]]: the mathematical layer of that programme — the logits of an attention-only transformer as a sum of paths through the residual stream, each head split into a query-key circuit that decides where it attends and an output-value circuit that decides what it writes.
13. [[Attribution graphs]]: the endpoint — a directed graph of the linear effects between the active features of one prompt, read off a sparse replacement model — and the open problem [[In-context learning in pretrained language models]]: whether the mechanisms that explain in-context learning in small models trained on synthetic tasks — gradient descent in the forward pass, Bayesian inference over latent concepts, copying by induction heads — operate in the large language models readers train, or whether in-context learning there runs on other computations.
