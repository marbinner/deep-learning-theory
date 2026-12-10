---
type: architecture
summary: "Theory specific to attention-based sequence models."
home: "[[Architectures]]"
prerequisites: []
review: draft
---

> [!claim]
> A transformer is a stack of layers in which every token mixes with every other token through one attention layer and with nobody through one position-wise network, so a signal travels between any two positions in a constant number of steps; in-context learning studies show that trained transformers match, in the settings they test, the estimator of the function class their prompts are drawn from — least squares on linear prompts, and a depth-dependent choice among gradient descent, ridge regression and least squares — and that in the small attention-only models [[olsson2022induction]] ablate, removing the induction heads removes almost all of that ability.

**Transformers** are the architecture of the language models that do in-context learning, machine translation and most of current sequence modelling. [[vaswani2017attention]] proposed them as a sequence transduction model built from stacked self-attention and position-wise feed-forward layers alone, dispensing with recurrence and convolutions entirely. What matters for the theory is what the architecture buys: a self-attention layer connects all positions with a constant number of sequentially executed operations, so paths between distant positions are short and the layer parallelizes over the sequence; and the same layer, run over a prompt that holds examples and a query, computes a weighted sum over the examples whose weights are dot products of learned projections. The rest of this page states what the architecture is, what is known about what trained transformers compute, and what remains open.

## Definition

The architecture is four pieces, each a note of its own:

- The attention layer:

![[Scaled dot-product attention]]

- Several attention layers on their own projections, concatenated and projected once more:

![[Multi-head attention]]

- The network applied to each token separately:

![[Position-wise feed-forward network]]

- The order information the model has no recurrence to give it:

![[Sinusoidal positional encoding]]

An encoder or a decoder of the original model is a stack of six of these layers: each layer is a multi-head self-attention sub-layer and a position-wise feed-forward sub-layer, each wrapped in a residual connection and followed by layer normalization, and the decoder adds a third sub-layer of masked attention over the encoder output so that a prediction depends only on earlier positions. The source is [[vaswani2017attention]], whose Section 3 defines all of it.

## What its structure assumes

The architecture makes three commitments that the results below inherit.

- **Attention as the only mixer.** All mixing between tokens happens in the attention sub-layers; the feed-forward network acts on each token on its own. A result about what a transformer computes therefore has to say what its attention does.
- **A constant number of sequential operations.** The Table 1 comparison of the source counts per-layer complexity, sequential operations and path length: self-attention is $O(n^2 \cdot d)$ per layer, $O(1)$ sequential operations and path length $O(1)$, against $O(n)$ sequential operations for a recurrent layer. This is a count of operations, not a measurement, and it holds for a full attention layer; the restricted variant of the same table trades path length that grows with the sequence length for a smaller constant.
- **Order comes from the positional encoding.** The sinusoidal encoding is added to the embeddings and is not learned in the original model; the paper's variation study finds learned positional embeddings nearly as good, and the paper says the sinusoidal form was chosen because it *may* allow extrapolation to longer sequences, not because it shows it does.

## Theory specific to it

**What a layer can compute.** The first exact results are constructions on the [[Linear attention model (definition)|linear attention model]], the transformer layer with the softmax removed. On tokens that carry an example and its label, one layer can be given weights whose update is exactly one step of gradient descent on the squared error of a linear model fitted to the tokens, and stacking the construction makes each further layer perform one further step.

![[A linear self-attention layer implements one step of gradient descent]]

![[Stacked linear self-attention layers perform further gradient steps]]

The same paper builds the paired input–label tokens the construction needs by copying, and finds that trained linear self-attention layers match the construction after a scalar correction, while deeper trained models align with a curvature-corrected variant of gradient descent.

![[A copying attention layer can build the token format for gradient descent]]

![[Trained self-attention layers match the gradient-descent construction]]

For the softmax architecture itself, a transformer with a constant number of layers can be given weights that compute one step of gradient descent on a ridge-regularized linear regression objective, and a layer that copies can build the token format the construction needs.

![[A transformer can implement one step of gradient descent on linear regression]]

These are upper bounds on what a transformer *can* compute, not statements about what training finds; the constructions are proved for models whose weights are given, not learned.

**What training finds.** On prompts from linear functions, a trained transformer predicts like the estimator of the class. [[garg2022what]] train a 12-layer transformer on prompts from 20-dimensional linear functions and find its error tracks the minimum-norm least squares estimator fitted to the same in-context examples; the same paper finds the match holds for sparse linear functions, depth-4 decision trees and two-layer networks, against Lasso, tree learners and a trained network, though the model trained on two-layer-network prompts and evaluated on linear functions learns them at a rate slower than least squares.

![[Transformers in-context learn linear functions as well as least squares]]

![[Transformers in-context learn sparse linear functions, decision trees and two-layer networks]]

[[akyurek2023what]] show the match is an algorithm that depends on depth: trained in-context learners are best matched by a single gradient step at one layer, by ridge regression at two to four layers, and by ordinary least squares at eight or more, and on noisy prompts the penalty that best explains the learner is the Bayes-optimal ridge penalty.

![[In-context learning changes algorithm with model depth]]

![[Trained in-context learners match least squares and Bayes-optimal ridge regression]]

**What forms during training on text.** On decoder-only transformers trained on web text, [[olsson2022induction]] find that in-context learning develops abruptly in a narrow early window in which induction heads form and the loss bumps; the one-layer model forms neither. Removing the heads that score as induction heads at test time removes almost all of the in-context learning of the small attention-only models, which the paper says appears to come from these heads; this is causal evidence, though only for those models.

![[Induction heads form during the phase change of in-context learning]]

![[Removing induction heads removes most in-context learning of small models]]

**How the loss scales.** [[kaplan2020scaling]] measure the test loss of transformer language models falling as a power law in the number of non-embedding parameters, the dataset size and the compute needed to train, with exponents near 0.076, 0.095 and 0.050; the trends hold over eight orders of magnitude in the compute, six in the number of parameters, and over two in the dataset size.

![[Power-law scaling of the loss with parameters, data and compute]]

**Delayed generalization.** [[power2022grokking]] find that small transformers on binary operation tables reach near-perfect training accuracy long before their validation accuracy rises above chance, and only much later does the validation accuracy become near perfect; the phenomenon is most pronounced for training-set fractions close to the smallest at which the operation is learned within the budget.

![[Grokking of transformers on binary operation tasks]]

## Open questions

- **What does training find, beyond the constructions?** The gradient-descent constructions show what a layer can be given weights to do; the trained-model results show agreement in predictions, and [[akyurek2023what]] note that its constructions are upper bounds on what suffices to implement an algorithm, "though not necessarily learn" it, and that in-context learning "does not necessarily involve minimum-risk prediction". Whether a trained transformer implements gradient descent, ridge regression or something else as its depth and width grow is open, and the depth-dependent algorithmic phase transitions of [[akyurek2023what]] show the answer is not one algorithm for all depths.
- **What are induction heads, exactly?** The ablation evidence is causal but exists only for small attention-only models; the full-scale models are not ablated, and in models with MLP layers the paper says the evidence is only suggestive. Whether the mechanism that forms induction heads is the mechanism of in-context learning at scale is open.
- **Why do the scaling exponents have the values they do?** The power laws are measured, and why the exponent is set mainly by the data distribution is treated on [[Theory of neural scaling laws]], not here.
- **What does the positional encoding do?** The paper's claim that a fixed offset is a linear map of the sinusoidal encoding is stated, not proved, and the planned page on the [[Positional encoding|positional encoding]] collects what is known about extrapolation in length.
- **What does attention express?** Universality for sequence-to-sequence maps and the limits set by depth, precision and circuit complexity are the subjects of the planned page on the [[Expressivity of transformers|expressivity of transformers]].