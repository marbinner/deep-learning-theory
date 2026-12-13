---
type: concept
summary: "Transformers trained on prompts drawn from a function class match the optimal estimator for that class."
home: "[[Scale and emergence]]"
prerequisites: ["[[In-context learning]]"]
frameworks: []
models: ["[[Linear regression]]"]
explains: ["[[In-context learning]]"]
status: partial
review: draft
---

> [!claim]
> A transformer trained from scratch on prompts drawn from a function class predicts comparably to the algorithm the paper compares it with for that class — least squares for linear functions — and, for linear functions, the paper argues against memorization of the functions or prompts it was trained on as the explanation of its performance.

**In-context learning of function classes** is the controlled version of in-context learning: instead of asking a language model to do a task it may have seen before, one fixes a class of functions $\mathcal{F}$, a distribution over the functions of the class and a distribution over the inputs, generates prompts from them, and trains a model from scratch to predict the value of the function at the query input. The question the setup asks is whether the trained model does what the best estimator of that class does, and the point of the control is that the answer can be checked: the estimator is known, the data are generated, and nothing else is available to the model. [[garg2022what]] propose the framework and test it on four classes; [[akyurek2023what]] and [[vonoswald2023transformers]] ask what computation a trained learner performs and construct transformers that implement learning algorithms; neither shows that training finds those weights. The phenomenon itself, seen in language models, is [[In-context learning]]; this page is the setting in which it is measured.

## Intuition

The framework turns a vague ability into a measurement. A prompt is $k$ input-output pairs of one function, followed by a query input, and the model has to return the value of the function at that input. Its parameters never change: everything the prompt contributes is in the forward pass. The class, the distribution over its functions and the distribution over the inputs are chosen by whoever trains, so the optimal estimator of the class is known in advance and the trained model can be compared with it. The comparison is against the estimator, not against a threshold: for linear functions with Gaussian inputs and Gaussian weights the optimal estimator is the [[minimum-norm least squares estimator]], which the paper calls a lower bound to the best error one can achieve, so a model that in-context learns the class is measured against the error of that estimator.

Two questions then carry the rest of the work, and the sources keep them apart. The first is whether the match holds: does the trained model reach the error of the estimator on prompts it was not trained on, and does it stay near it when the prompts move away from the training distribution? The second is what computation produces the match: which algorithm, if any, does the forward pass run? The first is answered by measurement and the second by construction and by fitting candidate algorithms to the predictions of a trained model; [[akyurek2023what]] keep the two apart, since the constructions show only that a transformer can express the algorithms, and a trained learner might implement other algorithms.

## The smallest model that shows it

The smallest model in which one learning step can be written down exactly is a single linear self-attention layer: a [[Linear attention model (definition)|linear attention model]] layer acting on tokens that hold an input and its label. There is no softmax and no feed-forward block, so the update is a matrix product, and it can be made to be one step of [[Gradient descent (definition)|gradient descent]] on the squared error of the examples in the input.

![[A linear self-attention layer implements one step of gradient descent]]

Two things about the construction matter for what follows. It is not unique — only the product of the projection with the value matrix and the product of the key with the query matrix are fixed, and a common rescaling of the two products leaves the update unchanged — so the weights of a trained layer are compared with it only after a scalar correction. And it says nothing about how the weights are found: it is a statement about what the architecture can compute.

![[Stacked linear self-attention layers perform further gradient steps]]

The same is true of the two theorems for a full transformer. [[akyurek2023what]] build a transformer of a constant number of layers and $O(d)$ hidden units that computes one step of gradient descent on a ridge-regularized objective, and one of $O(d^2)$ hidden units that computes one Sherman–Morrison update of the closed-form ridge solution.

![[A transformer can implement one step of gradient descent on linear regression]]

These are upper bounds on the capacity a transformer needs to run a learning algorithm. They leave open whether training finds such weights, which is a separate question, answered by experiment.

![[Trained self-attention layers match the gradient-descent construction]]

The experiments of [[vonoswald2023transformers]] train single linear self-attention layers on regression tasks and find excellent agreement between the trained weights and the construction after a scalar correction, in predictions, in the sensitivities to the query input and in loss; the agreement is approximate, not exact, because the initialization of the inner linear model is hidden in the trained parameters. Deeper models of the same paper outperform plain gradient descent and align instead with a variant that transforms the inputs before the step, which the authors call GD++ and, on the evidence of the condition numbers of the transformed Hessian, hypothesize to be an iterative curvature correction.

## Formal statement

What a transformer can compute is a proved statement, and it is proved by construction rather than by a limit. The smallest is the layer above, [[A linear self-attention layer implements one step of gradient descent]], Proposition 1 of [[vonoswald2023transformers]]; its stack, [[Stacked linear self-attention layers perform further gradient steps]], is Section 3.2 of the same paper. For a full transformer the two theorems are Theorems 1 and 2 of [[akyurek2023what]], each built from the operations of their Lemma 1: the construction of Theorem 1 chains `mov`, `aff` and `mul`, and that of Theorem 2 uses `div` as well. What a trained learner computes is not a theorem. It is measured by two distances between the learner and each candidate algorithm, the squared difference of their predictions and the difference of the linear weight vectors they imply, and the algorithm with the smaller distance is the one the learner matches:

![[Trained in-context learners match least squares and Bayes-optimal ridge regression]]

![[In-context learning changes algorithm with model depth]]

The measurement is behavioural. A match in prediction says that the learner and the estimator agree on the query inputs that were tried; it does not say that the learner computes the estimator, and [[akyurek2023what]] say so themselves.

The framework that these statements are made in is the definition itself:

![[In-context learning (definition)]]

and the class on which most of the evidence stands is its linear case, with the inputs and the weight vector drawn independently from the isotropic Gaussian:

![[Prompts from a linear function class]]

## Evidence and limits

The evidence is empirical, at small sizes, and its clearest form is a comparison with an estimator that is known to be good. [[garg2022what]] train a 12-layer transformer of 9.5 million parameters from scratch on prompts of 20-dimensional linear functions and plot its normalized squared error against the number of in-context examples:

![[Transformers in-context learn linear functions as well as least squares]]

The comparison is a fair one because the baseline is the optimal estimator for this problem, which the paper calls a lower bound to the best error one can achieve, and the model's error decreases at a rate comparable to it over the numbers of examples it plots. The simpler baselines — nearest neighbours, and averaging the products of inputs and labels — do worse, so the model is not merely doing something easy.

The first rival explanation is memorization: the model may have seen the function, or a prompt like it, during training. Two measurements rule it out.

![[In-context predictions are not explained by memorization of training prompts]]

The second measurement gives the model the benefit of the doubt: it asks what error the best of the training weight vectors would make on a fresh function, and even that error is far above the model's. What replaces memorization is not identified by the measurement.

## Classification tasks

The statements above are about regression tasks. The same controlled setting has a classification counterpart, in which the prompts carry labeled examples of several classes and the query is classified by the [[Linear attention model|linear self-attention model]]: the class centers are drawn from a [[Spectral in-context classification task|spectral generator]] whose singular spectrum is a control on the anisotropy of the class centers, and training on such tasks converges in direction to a multiclass attention max-margin solution. The generalization guarantees read the [[Stable rank of a matrix|stable rank]] of the test class-center spectrum: the error of the max-margin classifier on a balanced test task decays with it, the per-label sample complexity it needs is near optimal, and test-time label imbalance biases the bound toward majority classes, with the stable rank as a buffer.

![[In-context multiclass classification error decays with the stable rank of the test class centers]]

![[In-context sample complexity of multiclass classification is near optimal per label]]

![[Test-time label imbalance biases in-context multiclass classification toward majority classes]]

All three are the guarantees of [[yoon2026transformers]], which extend the binary in-context classification results of Frei and Vardi (2025) and Magen and Vardi (2025) — papers without notes here — to the multiclass setting; the implicit bias they read off is [[Gradient descent on multiclass in-context classification converges in direction to the max-margin solution]].

The framework is also a test of what survives a change of distribution. The same trained model, evaluated on prompts that differ from those it was trained on, keeps close to least squares in most of them:

![[In-context learning of linear functions degrades gracefully under distribution shift]]

The failures are as informative as the successes. A skewed input covariance makes the error plateau, which the paper says is not perfect robustness to that mismatch, and scaling the prompt inputs by a factor of three makes the error much worse, which the paper says is less robust than scaling the weights. With noisy outputs the optimal estimator is ridge regression rather than least squares, and the paper says that a model trained on noiseless prompts cannot be expected to have learned it; the error curve the model shows is the [[Double descent|double descent]] curve, which the paper says is known to manifest for the least squares estimator.

Beyond linear functions the same training produces models that in-context learn three further classes:

![[Transformers in-context learn sparse linear functions, decision trees and two-layer networks]]

Each of the three is a case in which the paper compares the model with an algorithm other than least squares: Lasso for the sparse weights, greedy tree learning and gradient-boosted trees for the decision trees, and a two-layer network of the same architecture trained on the in-context examples for the two-layer networks; for the two-layer networks the same model is also compared with least squares and in-context learns linear functions. Least squares is what the paper calls no longer optimal only for the sparse class; for the other two it compares with the algorithms it has, and says of the decision trees that the space of efficient algorithms is not well understood. The trained model does as well as or better than the algorithm used for its class on the decision trees, and comparably to it on the sparse weights and the two-layer networks. The paper does not identify what the model computes in any of the three cases.

[[anato2026softmax]] extend the setting from these classes to a class of functions whose smoothness varies across the input: the Besov balls, which contain the heterogeneous regime with integrability index below two that the earlier in-context analyses did not cover. On that class the same question has a proved answer at the level of rates: a constructed softmax transformer trained as an empirical risk minimizer on $T$ tasks reaches the minimax rate for the ball up to a logarithmic factor, with sufficiently many pretraining tasks,

![[An in-context transformer empirical risk minimizer attains the minimax rate over Besov balls]]

and no rule of any architecture does better, so the rate is optimal up to that factor,

![[No in-context rule beats the minimax rate over Besov balls]]

The construction is what separates it from the earlier in-context analyses: the transformer reads the responses of the prompt through its bandwidth tokens, which is exactly what the class of clipped affine-in-response rules — a class that contains the constructions used in several previous Transformer analyses — cannot do, and that class is provably rate-suboptimal in the heterogeneous regime,

![[Clipped affine-in-response rules are rate-suboptimal in heterogeneous in-context regression]]

Unlike the pages above, this evidence is a rate and a construction, not a trained model: the guarantee concerns an empirical risk minimizer over a transformer class whose sizes the proof prescribes, and the source says it does not characterize gradient-based pretraining. The simulation in the paper is a smaller three-block transformer trained from random initialization that beats the Nadaraya–Watson smoothers and the RBF kernel ridge regression on heterogeneous tasks, while a learned multiscale reference and a practical Lepski estimator do as well or better, with finite-sample exponents that do not verify the theoretical rate over the tested range.

> [!warning] What the evidence does not settle
> - The constructions are upper bounds: they say what a transformer can compute, not what training finds. The behavioural experiments say what a trained model's predictions agree with.
> - The sizes are small. The main results are at 8 to 20 input dimensions, with at most 16 layers in [[akyurek2023what]] and at most 9.5 million parameters in [[garg2022what]]; [[garg2022what]] also explore problem dimensions up to 50 in its capacity experiments.
> - The classes are simple. Linear, sparse linear, depth-4 trees and two-layer networks are not the classes a language model is trained on, and nothing here says what happens on text.
> - One class at a time. Each model is trained on one function class; whether a single model can in-context learn several at once is not tested.

> [!open] What is open
> - What algorithm a trained transformer implements for a class beyond linear functions. [[garg2022what]] do not identify it, and for decision trees they note that the efficient algorithms are not known.
> - How far the results carry to language models. All three papers leave the question open: [[garg2022what]] says the extent to which such behaviour exists in large language models is still open, [[akyurek2023what]] says its methodology could be applied to language models with much work remaining, and [[vonoswald2023transformers]] expects its findings to explain only a limited part of the process; the question has a page of its own, [[In-context learning in pretrained language models]].
> - How the in-context learning loss depends on the complexity of the class, the capacity of the model and the number of training prompts. [[garg2022what]] raise it and do not answer it.

## Relation to other ideas

- [[In-context learning]] is the phenomenon; this page is the controlled setting in which it is measured. The definition says nothing about the kind of model — it is stated for a model $M$ — while the setting fixes a class, the distributions over its functions and over the inputs, and the estimator the model is compared with.
- [[In-context learning as gradient descent]] is the explanation that Hypothesis 1 of [[vonoswald2023transformers]] states: that in-context learning in the Transformer forward pass is gradient-based optimization of an implicit inner loss built from its in-context data. [[In-context learning as Bayesian inference]] is the other explanation, which treats pretraining as a distribution over tasks and in-context prediction as inference over the task the examples reveal; [[In-context learning]] develops both accounts and the papers each rests on.
- [[In-context versus in-weights learning]] is the question the memorization measurement answers in one direction: a model trained on few distinct functions still predicts far better than the best of them, so the prediction did not come from the weights.
- [[Induction heads]] are a copying mechanism that [[vonoswald2023transformers]] read through their own lens: their copying layer (Proposition 3) is a layer that merges the label of an example into the token that carries its input, which is the token format the gradient-descent construction needs, and the paper suggests that induction heads could be understood as a specific case of in-context learning by gradient descent.
- [[Minimum-norm interpolation]] is what happens when the problem is underdetermined: the least squares estimator selects the minimum-norm weight vector among the exact fits, and the trained learner agrees with that predictor ([[akyurek2023what]], on prompts with fewer examples than input dimension).
- [[Double descent]] appears in the error of the linear-function model when the in-context outputs carry noise, as it does for least squares.
- [[Transformers]] is the architecture; [[Linear attention model]] is the model in which the construction is exact, and the one in which the experiments of [[vonoswald2023transformers]] are run.
- [[In-context learning in pretrained language models]] is the open question that this setting leaves open: whether the mechanisms found in small models trained on synthetic tasks operate in a language model trained on text.
