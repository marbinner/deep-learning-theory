---
type: concept
summary: "Attention as kernel smoothing, as retrieval from an associative memory and as learned routing of information."
home: "[[Architectures]]"
prerequisites: ["[[Linear regression]]", "[[Gradient descent]]"]
frameworks: []
models: ["[[Linear attention model]]"]
explains: ["[[In-context learning]]"]
status: partial
review: draft
---

> [!claim]
> An attention layer computes a weighted sum of the value vectors of the tokens, the weights being the softmax of the scaled dot products of a query with the keys — and the same layer, read three ways, is a kernel smoother over its inputs, an associative memory written as outer products and read by a matrix-vector product, and the learned router that induction heads show forming in training.

**Attention mechanism** is the layer that [[vaswani2017attention]] introduced as the whole of a sequence model: every token of a sequence is mapped to a query, a key and a value by linear maps, and each token's output is a weighted sum of all the tokens' values, the weight on each value being computed from the compatibility of the query with the key ([[Scaled dot-product attention]] gives the definition and its notation). The layer matters because it replaced recurrence in the state-of-the-art sequence model of 2017: [[schlag2021linear]] showed that a self-attention layer without the softmax is a fast weight programmer — an associative memory — and [[vonoswald2023transformers]] showed that with constructed weights one layer performs one step of gradient descent on the examples in its input. This page reads the same layer three ways — as kernel smoothing, as associative memory and as learned routing — a framing of its own, not a claim any paper makes; the statements below say where each reading is proved and where it is only heuristic.

## Intuition

Start from what the layer computes, and let the weights be anything. Token $j$'s query $q_j$ is scored against every key $c_i$; the softmax turns the scores into weights that sum to one; the output is the weighted average of the values. Three questions then ask themselves, and each has an answer the theory has made precise.

**What does a weighted average of the tokens' values compute?** If the values are labels and the weights are similarities between inputs, the layer computes a kernel smoother: the prediction at a query is a weighted sum of the in-context labels, with the weight of each label a function of how similar its input is to the query's ([[tsai2019transformer]] read the softmax layer this way; [[vonoswald2023transformers]] prove the version for one gradient step, below). The scale $1/\sqrt{d_k}$ in the scores is there because, for large $d_k$ as [[vaswani2017attention]] suspect, the dot products grow large in magnitude and push the softmax into regions where it has extremely small gradients.

**What is the layer's memory?** Remove the softmax and the layer's output is the matrix $M = \sum_i v_i c_i^\top$ applied to the query: the tokens have written their associations as outer products into one matrix, and the query reads it by a matrix-vector product. That is exactly the write and read of a fast weight programmer of the early '90s ([[schlag2021linear]]), and it comes with the limit that any such memory has: keys that are not orthogonal interfere, so more associations than the key space has dimensions cannot be retrieved cleanly ([[A linear attention layer retrieves mixed values once it stores more associations than its keys have dimensions]]).

**What does training make the layer do?** On in-context regression tasks, trained linear self-attention layers match the weights of the gradient-descent construction — one layer, one step ([[vonoswald2023transformers]], and the notes embedded below); for $L$ layers the construction stacks into $L$ steps, and the trained models there outperform $L$ steps of plain gradient descent and align with its curvature-corrected variant GD++. And in language models trained on text, the heads that form at the phase change of [[In-context learning|in-context learning]] are [[Induction head|induction heads]]: heads that complete a repeated pattern by attending to where the pattern continued last time ([[Induction heads]]) — routing, learned, inside the layer.

## The smallest model that shows it

The smallest setting in which the kernel-smoothing reading is an exact computation is the [[Linear attention model]]: tokens $e_j = (x_j, y_j)$ that carry an input and its label, a [[Linear regression (definition)|linear regression]] task in the background, and one layer of [[Linear attention model (definition)|linear attention]] with the softmax removed. Give the layer the weights of the construction below — the key and query matrices select the input part of each token, so token $j$ weights token $i$ by $x_i^\top x_j$; the value matrix carries the residual $A x_i - y_i$ of the model being fitted; the projection scales by $\eta/n$ — and one layer update is exactly one step of [[Gradient descent|gradient descent]] on the squared error of the $n$ in-context examples, with the step written into the labels of every token instead of into the weights.

Start that step from a zero weight matrix $A_0 = 0$ and read out the query token. The prediction is

$$\hat{y} = \frac{\eta}{n} \sum_{i=1}^{n} y_i \, x_i^\top x' ,$$

the label of each example weighted by its inner product with the query input: an unnormalized Nadaraya–Watson kernel smoother, with the kernel $K(x, x') = \frac{\eta}{n}\, x^\top x'$. Every symbol in the statement below is the one this paragraph uses; the statement is Proposition 1 of [[vonoswald2023transformers]] with its Appendix A.8.

## Formal statement

The layer's definition, in this wiki's notation, with the source's own words under it:

![[Scaled dot-product attention]]

What one layer can be given weights to do on in-context examples — one step of gradient descent, exactly:

![[A linear self-attention layer implements one step of gradient descent]]

What the same layer computes when the step starts from a zero weight matrix — kernel smoothing of the in-context labels:

![[A self-attention layer with a feature-map similarity is an unnormalized kernel smoother]]

What the layer is as a memory when the softmax is removed — an outer-product write and a matrix-vector read, with the interference that follows once there are more associations than the keys have dimensions:

![[A linear attention layer retrieves mixed values once it stores more associations than its keys have dimensions]]

The two further statements of the source complete the picture: the construction stacks, so $L$ layers perform $L$ gradient steps; trained one-layer weights are found to match the construction, and trained deeper models align with its curvature-corrected variant.

![[Stacked linear self-attention layers perform further gradient steps]]

![[Trained self-attention layers match the gradient-descent construction]]

[[tandon2026context]] read the softmax of the scaled dot products as an approximation of the heat kernel on the data manifold, and give weights for a softmax transformer layer — a query, a key and a value matrix that depend only on a diffusion time and the learning rates — for which the layer is exactly one step of normalized heat-kernel descent on the in-context loss, the softmax cancelling the kernel's prefactor so that the attention weights are the normalized Gaussian at that time:

![[A softmax transformer layer implements normalized heat-kernel descent]]

The same paper's experiments find that a trained single-layer softmax transformer, and only it, reaches the error of one step of intrinsic heat-kernel descent on the torus, the sphere and the rotation group, and that its trained weights come within $1.6\%$, $0.8\%$ and $5.5\%$ of the construction's, up to attention-equivalent matrices:

![[A trained softmax layer matches one step of intrinsic heat-kernel descent]]

## Evidence and limits

- **What is proved, and for which layer.** The kernel-smoothing equivalence is a proposition about a linear self-attention layer with constructed weights and a zero initial weight matrix, with an MLP in front (or without one); the one-step construction is a proposition of the same kind. The softmax layer matches the construction only approximately: the source shows its scores equal the linear scores plus an offset, and reports that a single layer of softmax self-attention cannot match gradient descent on their tasks, and that LayerNorm behaves similarly; the authors hypothesise that gradient descent is an optimal update for the limited capacity of one layer. The capacity statement is heuristic — an orthogonality argument the source demonstrates on toy retrieval tasks and supports by tensor-product representation theory, not a theorem with a bound.
- **What training finds, and where.** The trained-layer results are empirical, on small linear-regression tasks with a fixed token format and gradient-descent learning rates tuned by line search: trained weights match the construction after a scalar correction, and deeper trained models align better with a curvature-corrected variant of gradient descent (GD++) than with plain gradient descent. Whether the same mechanism operates in large language models the source leaves open, and says its findings may explain only a limited part of in-context learning.
- **What the mechanism-level evidence covers.** The induction-head evidence is causal only for small attention-only models: [[Removing induction heads removes most in-context learning of small models]] reports the ablations there, calls the same ablation on models with MLPs only suggestive, and has no ablation at full scale. The heads themselves are defined empirically, on repeated random token sequences ([[Induction head]]).
- **What the papers do not show.** [[vaswani2017attention]] defines the layer and shows it works on translation and parsing; it states no theorem about what the layer computes. [[katharopoulos2020transformers]] linearizes the layer for speed and shows its recurrent form at inference; its layer computes a normalized weighted average with a chosen feature map, the exponential dot-product similarity being one choice its generalized form admits. [[tsai2019transformer]]'s kernel formulation is an interpretation and a tool for understanding the components, not a generalization theorem.
- **The universality question is open here.** The wiki has no statement note for the approximation capacity of the attention architecture — the natural next statement for this page, and one no paper note of this change supports yet.

## Relation to other ideas

- **[[In-context learning]]** is the phenomenon the gradient-descent reading explains: the layer's forward pass fits the examples in its input, with no weight update, and [[In-context learning as gradient descent]] collects the constructions and evidence.
- **[[Linear attention model]]** is the model system in which everything above is computed rather than sketched: the softmax removed, the tasks exactly solvable, the construction and its trained companion both stated for it.
- **[[Linear regression]]** is the task the constructions fit; the estimator one layer computes from the in-context examples is the one-step least-squares estimator, and [[Effective ridge regularization]] is what the same data does to it when the model is overparameterized.
- **[[Induction heads]]** are the learned-routing reading made empirical: heads that form at the phase change of in-context learning and whose removal takes most of it away in small attention-only models.
- **The associative-memory reading reaches beyond this page.** [[schlag2021linear]] place the layer in the line of fast weight programmers and tensor-product representations, and the planned [[Hopfield network]] page treats the link between attention and associative memory as energy minimization; the wiki has no page for the fast-weight view itself yet.
- **What is open.** Whether trained transformers in large models compute gradient descent or something else; what the softmax offset costs and whether a second head cancels it (the source's Appendix A.9 argues it approximately can); and the approximation capacity of the architecture, which no note of this change states.
