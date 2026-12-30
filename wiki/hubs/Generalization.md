---
type: hub
aliases: [Generalization in deep learning]
summary: Why do networks with enough capacity to fit anything generalize from the data they are trained on?
symbol: 'R-\hat R'
---

Classical learning theory explains generalization by limiting capacity: a model that cannot fit noise cannot be fooled by it. Deep networks can fit noise and generalize anyway. This hub covers the puzzle, what classical bounds do and do not say, the implicit preferences of the training algorithm, the behaviour of models that interpolate their data, and the roles of flatness, simplicity and the structure of the data.

## The puzzle

- [[Generalization puzzle]] — networks fit random labels perfectly yet generalize on real ones, so capacity alone cannot explain generalization.
- [[Memorization of random labels]] — standard networks reach zero training error on randomly labelled data.
- [[Overparameterization]] — having far more parameters than training examples, and why it helps instead of hurting.
- [[Interpolation]] — fitting the training data exactly, noise included, and still predicting well.

## Classical learning theory

- [[Uniform convergence]] — bounding the gap between training and test error over a whole hypothesis class at once, and why this may be unable to explain deep learning.
- [[Rademacher complexity]] — a data-dependent measure of how well a class can fit random signs.
- [[Norm-based generalization bounds]] — bounds that scale with norms of the weights and the margin instead of the parameter count.
- [[Margin theory]] — confident correct predictions on the training set as a route to generalization.
- [[Algorithmic stability]] — an algorithm whose output changes little when one training example changes generalizes.
- [[PAC-Bayes bounds]] — bounds for randomized predictors in terms of their distance from a prior, the source of the first non-vacuous bounds for deep networks.
- [[Compression bounds]] — a network that can be compressed to few bits generalizes.
- [[Information-theoretic generalization bounds]] — bounds in terms of the information the learned weights carry about the training set.
- [[Empirical evaluation of generalization measures]] — large-scale tests of which proposed complexity measures actually predict generalization.
- [[Nonparametric regression with deep networks]] — minimax rates of deep ReLU estimators for smooth and compositional targets.
- [[Stochastic convex optimization]] — the setting in which learning is possible without uniform convergence, and the algorithm, not the hypothesis class, decides the sample complexity.
- [[Fast rates]] — the conditions under which the excess risk falls as one over the sample size instead of one over its square root.
- [[Generalization bounds for transformers]] — capacity bounds for attention layers, and how they depend on the length of the sequence.
- [[Generalization of graph neural networks]] — bounds on the error of message-passing networks, by the size and the structure of the graphs.
- [[Test-set reuse]] — how much the repeated use of one test set overstates progress, in theory and on benchmarks that were built a second time.
- [[Universal rates of learning]] — how fast the error falls with the sample size for one fixed distribution, where the classical theory takes the worst distribution at each sample size.
- [[Multi-task learning theory]] — when learning several tasks through a shared representation needs fewer samples for each task than learning it alone.
- [[Active learning theory]] — how many labels a learner saves by choosing which examples are labelled, and when it saves none.
- [[Conformal prediction]] — prediction sets that contain the label with a chosen probability for any model, under exchangeability of the data alone.

## Implicit bias: what the algorithm selects

- [[Implicit bias of gradient descent]] — among the many solutions that fit the data, the optimizer picks particular ones without being told to.
- [[Minimum-norm interpolation]] — gradient descent on least squares from zero initialization converges to the interpolant of smallest norm.
- [[Max-margin bias on separable data]] — on separable data with logistic loss, gradient descent converges in direction to the maximum-margin classifier.
- [[Implicit bias in matrix factorization]] — gradient descent on factorized matrices favours solutions of low rank.
- [[Implicit bias of homogeneous networks]] — homogeneous networks trained with logistic loss converge in direction to stationary points of a margin-maximization problem.
- [[Implicit bias in diagonal linear networks]] — the scale of initialization moves the bias between minimum Euclidean norm and sparsity.
- [[Optimizer-dependent implicit bias]] — different optimizers select different solutions, as with steepest descent in other norms and adaptive methods.
- [[Low-rank bias]] — trained weight matrices and representations tend to have low effective rank.
- [[Implicit regularization of SGD]] — how gradient noise biases training towards flatter solutions.
- [[Early stopping]] — stopping before convergence as a regularizer, and the bounds that this gives.
- [[Dropout]] — zeroing random units during training, read as a regularizer with an explicit penalty.
- [[Square loss versus cross-entropy]] — what changes in the solution that training finds and in the guarantees when a classifier is trained with a regression loss.

## The overparameterized regime

- [[Double descent]] — test error peaks where the model just fits the training data, then falls again as the model grows.
- [[Benign overfitting]] — interpolating noisy labels can cost almost nothing in test error when the data has many unimportant directions.
- [[Tempered and catastrophic overfitting]] — a taxonomy of what interpolating noise does to test error: nothing, bounded harm or unbounded harm.
- [[Effective ridge regularization]] — the unused directions of an overparameterized model act as ridge regularization on the rest.
- [[Kernel regression learning curves]] — closed-form predictions of test error from the kernel's spectrum and the target's alignment with it.
- [[Differential privacy and memorization]] — what private training costs in accuracy, and what memorizing rare examples buys.
- [[Influence functions and data attribution]] — tracing a prediction back to the training examples that caused it.
- [[Multiple descent]] — test-error curves with more than one peak.
- [[Membership inference]] — telling from a model's outputs whether an example was in its training set, and what the success of the test says about memorization.
- [[Machine unlearning]] — removing the influence of chosen training examples from a trained model without training again, and how removal is defined and verified.
- [[Dataset distillation]] — a small synthetic set on which training reaches close to the accuracy of the full dataset, and what such a set encodes.
- [[Data poisoning and backdoors]] — training examples placed by an adversary that change what the model learns, and what can be guaranteed against them.

## Flatness and simplicity

- [[Flat minima]] — the hypothesis that solutions in wide basins generalize better, and the objections to it.
- [[Sharpness-aware minimization]] — training that explicitly seeks flat regions, and what it actually regularizes.
- [[Simplicity bias]] — networks prefer simple functions, both at initialization and under training.
- [[SGD as a Bayesian sampler]] — the hypothesis that training samples functions roughly in proportion to their volume in parameter space.
- [[Minimum description length]] — generalization as compression: the best model is the one that describes the data most briefly.
- [[Bayesian deep learning]] — the marginal likelihood, posterior averaging, and what they explain about generalization.
- [[Local learning coefficient]] — a measure of the degeneracy of a solution from singular learning theory, used as an effective parameter count.
- [[No free lunch theorems]] — no learner generalizes on all problems, so the explanation must lie in the match between inductive bias and data.

## Structure in data

- [[Manifold hypothesis]] — natural data concentrate near low-dimensional sets inside the ambient space.
- [[Intrinsic dimension]] — the effective dimension of data, of representations, and of the subspace in which training needs to move.
- [[Inductive bias of architectures]] — how convolution, attention and other design choices encode assumptions about data.
- [[Memorization and the long tail]] — for long-tailed data, memorizing rare examples is necessary for the best generalization.
- [[Long-tailed mixture model]] — how often a learner sees each subpopulation and what it gains by memorizing rare examples.
- [[Learning under class imbalance]] — what gradient training does to rare classes, and the adjustments of the loss that correct it.
- [[Self-training and pseudo-labels]] — training on the model's own labels for unlabelled data, and the conditions under which this improves the model.

## Beyond the training distribution

- [[Adversarial examples]] — imperceptible changes to an input that flip the prediction, and the competing explanations for them.
- [[Law of robustness]] — fitting data smoothly requires many more parameters than fitting it at all.
- [[Shortcut learning]] — networks rely on easy, spurious features that fail when the distribution shifts.
- [[Distribution shift]] — what theory says about performance on data unlike the training set.
- [[Calibration]] — whether predicted probabilities match observed frequencies.
- [[Catastrophic forgetting]] — learning a new task erases an old one.
- [[Robust generalization]] — why adversarially trained networks generalize worse, and how many more samples robustness costs.
- [[Robust overfitting]] — in adversarial training the robust test error rises late in training while the robust training error keeps falling.
- [[Learning with noisy labels]] — what networks learn when part of the labels are wrong, and when they memorize the wrong ones.
- [[Extrapolation of neural networks]] — what a trained network computes outside the support of its training data.
- [[Meta-learning theory]] — bounds for learning a learner from many related tasks.
- [[Modular task sets]] — whether a learner can combine familiar modules in ways it never saw during training.
- [[Out-of-distribution generalization]] — performance under shift of the test distribution.
- [[Domain adaptation theory]] — bounds on the error under a new distribution by a divergence between the two distributions and the error of the best joint predictor.
- [[Invariant prediction across environments]] — learning a representation on which the optimal classifier is the same in every training environment, and when that identifies the invariant features.
- [[Group robustness]] — the error on the worst group when a feature predicts the label in most of the training data only, and why retraining the last layer helps.
- [[Distributionally robust optimization]] — minimizing the worst risk over a set of distributions near the training distribution, and what that does to an overparameterized model.
- [[Adversarial training theory]] — min-max training against worst-case perturbations: what it optimizes, when it converges and what it costs in accuracy on clean inputs.
- [[Certified robustness]] — classifiers with a proved radius inside which the prediction cannot change, by randomized smoothing or by bounds propagated through the network.
- [[Robustness-accuracy tradeoff]] — whether robustness to small perturbations has to cost accuracy, by the model of the data.
- [[Continual learning theory]] — what can be guaranteed when tasks arrive one after another and the data of earlier tasks is gone.
