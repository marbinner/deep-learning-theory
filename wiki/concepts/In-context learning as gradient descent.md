---
type: concept
summary: Constructions and evidence that attention layers implement steps of gradient descent on the examples in the prompt.
home: "[[Scale and emergence]]"
prerequisites: ["[[In-context learning]]", "[[Linear regression]]", "[[Gradient descent]]"]
frameworks: []
models: ["[[Linear attention model]]", "[[Linear regression]]"]
explains: ["[[In-context learning]]"]
status: partial
review: draft
---

> [!claim]
> A single linear attention layer can be given weights whose forward pass is exactly one step of [[Gradient descent|gradient descent]] on the squared error of a linear model fitted to the examples in the prompt; the construction stacks, so that each further layer takes a further step; and trained attention layers on regression tasks are found to match it, or a curvature-corrected variant of it.

**In-context learning as gradient descent** is the account of [[In-context learning]] that reads the forward pass of an attention layer as the computation of a learning algorithm on the data placed in the prompt. Two papers set it out, in parallel and with different models. [[vonoswald2023transformers]] build weights for one linear self-attention layer whose update on every token is the change of the labels induced by one step of gradient descent on the squared error of the in-context examples, and then show that training a layer on regression tasks finds those weights, up to a scalar correction. [[akyurek2023what]] build, for a transformer with softmax attention and a feed-forward block, an implementation of one step of gradient descent on a ridge-regularized objective, and then measure which algorithm trained learners match: on noiseless prompts ordinary least squares, on noisy prompts the ridge predictor whose penalty minimizes Bayes risk, and one step of gradient descent only in the one-layer models. What the two share is a hypothesis about the computation and behavioural evidence for it. What tells them apart is that one construction is exact for a layer it can be written down for, while the other is an upper bound on what a transformer can compute, and that the trained models of both papers are matched by algorithms rather than shown to run them.

## Intuition

> [!notation]
> - $\beta$ — the coefficient vector of the linear model that is fitted to the in-context examples: the $\beta$ of [[Linear model with additive noise]], with the noise that assumption allows set to zero.
> - $\tau$ — the diffusion time of the heat kernel, as the two statements of [[tandon2026context]] embedded below use it.

One step of [[Gradient descent|gradient descent]] on the squared error of a [[Linear regression|linear regression]] moves the coefficient vector of the model by a sum over the examples of the residual times the input. The same sum can be read the other way round: instead of a weight that changes, look at the labels, which change by the amount the weights would have produced on their inputs. A step of gradient descent is then a transformation of the data,

$$y_i \;\longmapsto\; y_i - (\beta' - \beta)^\top x_i ,$$

where $\beta$ is the coefficient vector before the step and $\beta'$ after it. A layer that writes such a transformation into the tokens performs the step. This is the move the construction makes. A linear attention layer forms keys and queries from the tokens, so the weight that token $j$ puts on token $i$ is an inner product of two linear maps of the two tokens, and it forms values from the tokens themselves. Give it a key and query matrix that read the input part of a token and a value matrix that carries the residual of the model being fitted, and the sum it writes into the label coordinate of token $j$ is the sum of the residuals weighted by those inner products: the change of the labels that one gradient step produces. Nothing in the layer knows about regression; the algorithm is in the weights it is given.

Two things follow, and they are the two halves of the account. The first is that the number of layers counts steps: the same weights applied again perform the next step, so a model of $L$ layers computes the prediction of the linear model after $L$ steps. The second is that the account is a claim about a computation, and a computation can be checked against a trained model. The prediction of a trained linear attention layer is a linear function of the query input, so its sensitivities to that input are the coefficients of the model it has fitted; comparing those with the coefficients that one step of gradient descent produces is a test the paper runs, and the match is what turns the construction from a possibility into evidence.

> [!warning]
> The construction needs the examples to arrive in a form a language model does not use: one token per example, carrying the input and its label together. [[vonoswald2023transformers]] address this with a copying construction and an experiment (their Section 4); the gap is part of what the account leaves open.

## The smallest model that shows it

The smallest setting in which the claim can be checked exactly is the one the construction is stated for: a [[Linear attention model]], one layer, one head, no MLP, acting on [[Paired input and label tokens|paired input and label tokens]] — a token $e_i = (x_i, y_i)$ for each of the $n$ in-context examples and a query token carrying the query input and a zero label. The examples come from one linear function with no noise ([[In-context examples from a linear teacher]]), the model being fitted has the coefficient vector $\beta$ declared above, and the objective the layer implements is one half of the mean squared error of that model on the examples. The tokens fix the condition on the data; the linear attention model fixes the architecture; the rest of the setting is free, and the statement below says so.

The construction is short enough to write out, and [[A linear self-attention layer implements one step of gradient descent]] gives it with the symbols of this wiki. The key and query matrices select the input part of each token, so that the score of token $j$ on token $i$ is $x_i^\top x_j$; the value matrix carries the residual of the model being fitted on example $i$; and the projection scales by the learning rate over the number of examples. What the layer then adds to the label coordinate of token $j$ is the mean of those residuals times those scores, with the sign of a gradient step, so that the label of the token becomes the label the fitted model would have given it. The weights are not unique: only the product of the projection with the value matrix and the product of the key with the query matrix are fixed, and a common rescaling of the two leaves the update unchanged.

## Formal statement

The claim about what a layer can compute is a proposition of [[vonoswald2023transformers]], with its learning rate, its loss and its tokens as conditions.

![[A linear self-attention layer implements one step of gradient descent]]

It holds for every number of examples and every input dimension, and whatever the initialization and the constant factors of the objective are: the statement is about one layer given weights, so it does not depend on how those weights were found. What it does not say is that training finds them. That is a separate, empirical question, and the paper answers it for its own tasks.

The construction stacks. Give each of $L$ layers the weights of one step, and the prediction on the query token is that of the linear model after $L$ steps.

![[Stacked linear self-attention layers perform further gradient steps]]

The second paper proves the same kind of statement for a transformer with softmax attention and a feed-forward block, on a ridge-regularized objective and a layout in which an input and its label sit in different rows of the input matrix.

![[A transformer can implement one step of gradient descent on linear regression]]

This theorem is an upper bound on what a transformer can compute, not a description of what training finds; the paper says so where it states it. Its second construction, of a Sherman–Morrison update of the closed-form ridge solution, needs $O(d^2)$ hidden units in place of $O(d)$, and no note of this wiki states it.

[[tandon2026context]] give the same account for a softmax transformer on data that lies on an unknown manifold, reading the softmax of the query–key scores as an approximation of the heat kernel of the manifold's geometry. One layer given the weights they construct performs one step of normalized heat-kernel descent on the in-context loss, the step size being set by the value matrix and the kernel time by a diffusion time that fixes the width of the attention:

![[A softmax transformer layer implements normalized heat-kernel descent]]

On a compact manifold with noiseless labels drawn from a continuous target, that single layer is a consistent in-context estimator of the target at the query, at a rate governed by the intrinsic dimension of the manifold and not by the ambient dimension:

![[In-context regression on a manifold converges at the rate of the intrinsic dimension]]

## Evidence and limits

The evidence is behavioural, on small regression tasks, in two papers whose tasks and models differ.

**What training finds.** [[vonoswald2023transformers]] train a single linear self-attention layer on linear regression tasks with $n = 10$ in-context examples, inputs uniform on $[-1,1]^{10}$ and teacher weights drawn from $\mathcal{N}(0, I)$, and compare it with one gradient step whose learning rate is tuned. The predictions, the sensitivities to the query input and the losses on held-out tasks agree; after a scalar correction of the trained weights, the two weight sets interpolate without an increase in the loss.

![[Trained self-attention layers match the gradient-descent construction]]

The agreement is not exact, and the paper says why: the coefficient vector of the inner linear model is hidden in the trained parameters, so the comparison is up to a rescaling. In the same paper, trained models with more than one layer do better than plain gradient descent and align better with a variant that transforms each input before the step; the authors interpret the transformation as an iterative curvature correction.

[[tandon2026context]] test their construction on in-context regression over three manifolds — the torus, the sphere and the rotation group — and find that a trained single-layer softmax transformer reaches the error of one step of normalized intrinsic heat-kernel descent, while linear, SiLU and ReLU attention end several times higher; the trained query–key product of the softmax layer comes within $1.6\%$, $0.8\%$ and $5.5\%$ of the weights the construction predicts, up to matrices that leave the attention unchanged. The paper states this as an indication that the trained model performs the descent, not as a proof that it does.

![[A trained softmax layer matches one step of intrinsic heat-kernel descent]]

**What algorithm a trained learner matches.** [[akyurek2023what]] train a 16-layer transformer with 512 hidden units on prompts of 40 examples from 8-dimensional linear functions, and compare it with textbook predictors in two ways: the expected squared difference of the two predictions on a new input, and the squared distance between the weight vectors that each predictor implies on test inputs. On noiseless prompts it agrees closely with ordinary least squares, which below the number of examples equal to the dimension is the [[minimum-norm least squares estimator]]. On noisy prompts the ridge penalty that best explains it is the one that minimizes Bayes risk, $\sigma^2/\tau^2$, at every noise level and prior variance tested.

![[Trained in-context learners match least squares and Bayes-optimal ridge regression]]

The match depends on the size of the model. Varying the depth at fixed dimension, one-layer models are best matched by a single gradient step, two- to four-layer models by ridge regression, and models with eight layers or more by ordinary least squares; a similar change appears when the hidden size is varied.

![[In-context learning changes algorithm with model depth]]

The paper calls these changes algorithmic phase transitions, and they are not a schedule in depth alone: the boundaries depend on the dimension and on the other hyperparameters. Both papers measure agreement of predictions and of implied weights, which is a statement about outputs; neither shows that the learner runs the algorithm it matches.

**Where the account is tested and where it is not.** The constructions concern linear self-attention and a transformer with a feed-forward block on linear regression, with at most 16 layers and at most 512 hidden units. The tasks are synthetic: a linear teacher, noiseless in the one-layer experiments of [[vonoswald2023transformers]] and with Gaussian noise in one set of those of [[akyurek2023what]]. [[vonoswald2023transformers]] report that softmax attention and layer normalization match gradient descent less well than linear attention in their tasks, and that a two-head softmax layer recovers part of the gap; the copying layer of their Section 4 had to use softmax attention. [[akyurek2023what]] probe the hidden states of a trained learner and find the moment vector $X^\top y$ decodable around layer 7 and the least squares weight vector around layer 12, both nonlinearly — the constructions of their Section 3 are linear in the inputs, so this is evidence that the trained model does something else, not that it does the construction.

**What the papers leave open.** [[vonoswald2023transformers]] leave regression with noisy data and weight regularization open, note that their findings may explain only a limited part of in-context learning, and leave the interplay of the MLPs with the attention layers to future work. [[akyurek2023what]] study linear regression only and do not test their account on language models. Neither paper's evidence reaches a model trained on text, and the question of whether the mechanisms of small synthetic models operate in large language models has a page of its own, [[In-context learning in pretrained language models]]. The wider empirical picture, in which a transformer trained on linear prompts predicts as well as least squares without any construction, is on [[In-context learning]].

## Relation to other ideas

- [[In-context learning]] is the phenomenon. This page is one of the two accounts of it that the sources of this page offer; the phenomenon page also reports the experiment that rules out memorization of the training prompts, and the robustness of the trained model to prompts that differ from those it was trained on.
- [[In-context learning as Bayesian inference]] is the other account, stated for a different object: the distribution that a model fitting its pretraining data reproduces, rather than the weights of a trained network.
- [[Linear attention model]] is the model system in which the construction is exact, and its page carries the layer, the stacking and what the model leaves out.
- [[Gradient descent]] is the algorithm the construction implements; [[Gradient descent (definition)|gradient descent]] as a definition is the condition the statement above holds under.
- [[Linear regression]] is the model system whose estimator the layer computes: the one-step prediction is the prediction of a linear model fitted to the in-context examples, and the least squares and ridge predictors that the behavioural experiments compare with are its own.
- [[Minimum-norm interpolation]] is what the agreement with ordinary least squares on underdetermined prompts means: with fewer examples than dimensions many coefficient vectors fit the prompt, and the learner's predictions follow the one of smallest norm.
- [[A copying attention layer can build the token format for gradient descent]] is the construction that produces the token layout the one-step construction needs, and the two-layer experiment that goes with it.
- **What is open.** Whether the mechanism operates in a model trained on text; what a trained model computes for function classes beyond linear functions, where [[garg2022what]] train models that in-context learn sparse linear functions, decision trees and two-layer networks without identifying an algorithm; and what happens with noisy data and weight regularization, which both papers leave open.
