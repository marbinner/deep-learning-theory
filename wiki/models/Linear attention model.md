---
type: model
summary: "A transformer layer with the softmax removed, tractable enough to solve in-context regression exactly."
home: "[[Model systems]]"
prerequisites: ["[[Linear regression]]", "[[Gradient descent]]"]
frameworks: []
explains: ["[[In-context learning]]"]
review: draft
---

> [!claim]
> Remove the softmax from a self-attention layer, and the layer becomes a memory whose contents are written as outer products of keys and values and read by a matrix-vector product. With this one change a single layer can be given weights that make it compute one step of [[Gradient descent|gradient descent]] on the squared error of the examples in its input, and a stack of layers computes further steps, so in-context regression on linear functions is solvable in closed form.

The **linear attention model** is a [[Transformers|transformer]] layer with the softmax removed, together with the in-context regression tasks it is studied on. It matters because it is the setting in which [[In-context learning|in-context learning]] becomes an exact computation rather than a hope: one layer of it can be given weights that make its forward pass perform one step of gradient descent on the examples placed in its input, and stacking layers performs further steps. The construction is due to [[vonoswald2023transformers]], building on the observation of [[schlag2021linear]] that a self-attention layer without softmax is a fast weight programmer. The figure shows the risk of the estimator that the model computes in the smallest case, one example and one parameter, against the ratio of parameters to samples: the interpolation threshold of [[Linear regression]].

## Definition

![[Linear attention model (definition)]]

The layer itself is the only change: every other part of a standard self-attention layer is kept. What the layer computes on the regression tasks below is fixed by the weights it is given, and those weights are constructed, not learned; what training finds is a separate, empirical question that the same paper answers in part.

## Why theory uses it

- **One layer is exactly one step of gradient descent.** On tokens that carry an example and its label, a single linear attention layer can be given key, query, value and projection matrices whose update is exactly the change of the labels induced by one step of gradient descent on the squared error of a linear model fitted to the tokens.

![[A linear self-attention layer implements one step of gradient descent]]

The construction is simple to state: the key and query matrices select the input part of each token, so the weight that token $j$ puts on token $i$ is $x_i^\top x_j$; the value matrix carries the residual $A x_i - y_i$ of the model being fitted; and the projection scales by the learning rate over the number of examples. The layer then writes the sum of the residuals, weighted by those inner products, into the $y$-entry of every token — which is precisely one gradient step.

- **Layers stack into steps.** Each further layer, given the same construction, performs one further step, so a model of $L$ layers computes the prediction of the linear model after $L$ steps of gradient descent.

![[Stacked linear self-attention layers perform further gradient steps]]

- **The tasks are exactly solvable.** On the tasks the source studies, the in-context examples come from a linear teacher with no noise, and the estimator the construction computes is one that [[Linear regression]] analyses in closed form. The construction is not unique: only the products of the projection with the value matrix and of the key with the query matrix are fixed, and a common rescaling of the two products leaves the update unchanged.

The figure on this page shows the smallest case: the risk of the one-step estimator against the ratio of parameters to samples in the [[Linear regression]] model. In the linear attention model this is the risk of the predictor that the layer computes from the in-context examples.

## What it reproduces

**In-context learning of linear functions, exactly.** A trained linear attention model given the construction performs one gradient step per layer, and its prediction on the query token is the prediction of the fitted linear model. The trained weights of [[vonoswald2023transformers]] are found to match the construction after a scalar correction, and to interpolate with it without increasing the loss, so the match is not only in the predictions but in the weights.

![[Trained self-attention layers match the gradient-descent construction]]

The same paper trains deeper models and finds that they outperform plain gradient descent and align with a curvature-corrected variant, GD++, which transforms each input before the step; the authors interpret the transformation as an iterative curvature correction. The construction of the one-step update is also the basis for a copying layer that builds the paired input–label tokens the construction needs, and for the account of in-context learning as gradient descent on [[In-context learning as gradient descent]].

**What it does not settle.** The construction shows what a layer *can* do; the experiments show what training finds on small regression tasks. Whether the same mechanism operates in large language models is left open by the source, and the paper says its findings may explain only a limited part of in-context learning. The behaviour of the model on noisy data and with weight regularization is left open, and the empirical part is on small regression tasks.

**In-context classification, with a max-margin bias.** On multiclass classification tasks whose class centers are drawn from a [[Spectral in-context classification task|spectral generator]], gradient descent on the cross-entropy loss of the trained key-query matrix converges in direction to the solution of a multiclass attention max-margin problem, and the generalization error of that solution decays with the [[Stable rank of a matrix|stable rank]] of the test class-center spectrum.

![[Gradient descent on multiclass in-context classification converges in direction to the max-margin solution]]

![[In-context multiclass classification error decays with the stable rank of the test class centers]]

These are the results of [[yoon2026transformers]], which train the merged key-query matrix directly, with the value block fixed, on balanced training prompts; [[In-context sample complexity of multiclass classification is near optimal per label]] and [[Test-time label imbalance biases in-context multiclass classification toward majority classes]] give its sample-complexity and imbalance companions.

## What it leaves out

- **It is not the standard transformer.** The softmax is gone, and with it the normalized attention weights. [[vonoswald2023transformers]] report that softmax attention and layer normalization match gradient descent less well than linear attention in their tasks, and that a two-head softmax layer recovers part of the gap by cancelling an offset; the copying layer of their Section 4 had to use softmax attention, not linear attention. The model therefore says nothing about what a standard transformer computes.
- **The construction is for one family of tokens.** The tokens carry an input and a label concatenated together, and the query token carries the query input and a zero label. Real sequences do not arrive in that format; the source addresses this with a copying construction and a two-layer experiment, and the gap is part of what the model leaves out.
- **No noise, no penalty, no non-linearity.** The tasks are noiseless linear regression with the squared error and no weight regularization; the source leaves noisy data, weight regularization and logistic regression open. With an MLP before the attention layer the construction extends to kernelized regression, but the kernel is then induced by the MLP, and the analysis of what the trained model computes is left to future work.
- **The exact solvability is of the construction, not of training.** What gradient-based training of the layer itself finds depends on the task distribution, the initialization and the optimizer, none of which the construction fixes; the experiments of [[vonoswald2023transformers]] use small models, a fixed token format and hand-tuned learning rates.

## Relation to other ideas

- [[In-context learning]] is the phenomenon the model explains in its setting, and [[In-context learning as gradient descent]] collects the constructions and evidence.
- [[Linear regression]] is the model system whose estimator the layer computes; the [[Gradient descent]] page gives the iteration the construction implements.
- [[Hopfield network]] is the associative-memory view of the same layer: [[schlag2021linear]] show that a self-attention layer without softmax is a fast weight programmer, and the planned page on the [[Hopfield network]] treats the link between attention and associative memory.
- [[Transformers in-context learn linear functions as well as least squares]] is the empirical companion in a larger model: a 12-layer transformer trained on linear prompts predicts as well as least squares, without the construction.
- [[A transformer can implement one step of gradient descent on linear regression]] is a different construction, for a transformer with softmax attention and an MLP, implementing one step of gradient descent on a ridge-regularized objective ([[akyurek2023what]]).