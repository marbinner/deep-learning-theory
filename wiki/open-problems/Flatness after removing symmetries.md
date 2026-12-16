---
type: open-problem
summary: "Can a measure of flatness invariant to function-preserving rescalings predict test error across optimizers and architectures?"
home: "[[Open problems]]"
prerequisites: ["[[Flat minima]]", "[[Sharpness (definition)]]"]
status: open
review: draft
---

> [!open]
> Can a flatness measure that is invariant to all function-preserving rescalings of a network's parameters predict test error across optimizers and architectures, or does the failure of flatness to track generalization persist after those symmetries are removed?

## The question

A flatness measure of a trained network assigns a number to a local minimum of the training objective, intended to be smaller for minima that generalize better. The [[Flat minima]] hypothesis and the measurements of [[keskar2016large]] use the geometry of the loss around a minimum for this purpose, often through the Hessian of the training loss or the [[Sharpness (definition)|sharpness]] defined by its largest eigenvalue. The objection of [[dinh2017sharp]] is that this geometry is not a property of the function the network computes: for a rectified network, rescaling the weights of one layer and the next in opposite directions leaves every prediction unchanged while changing the Hessian without bound.

The question on this page is whether replacing such a measure by one that is invariant to those function-preserving rescalings restores its ability to predict test error across different optimizers and architectures. No paper reviewed here states this exact question as a conjecture. What is missing for a precise statement is a fixed class of admissible measures, a fixed class of architectures and optimizers, a precise criterion for prediction (a correlation across independently trained networks, a ranking of solutions, or an upper bound on the test loss), and a specification of the data and training regimes in which the criterion is to hold. Different papers answer different parts of the question with different measures and settings, and none states a general positive or negative answer.

## What is known

The starting point is that the raw Hessian geometry of a rectified network can be changed without changing the function, so a measure that is not invariant to the rescaling symmetry cannot be a function-level explanation of generalization.

![[A rectified network minimum can be made arbitrarily sharp by rescaling its weights]]

Several measures have been constructed to remove this dependence. The quotient construction of [[rangamani2019scale]] removes layerwise positive rescalings geometrically and measures the spectral norm of the Riemannian Hessian on the resulting manifold; [[yi2019positively]] measures flatness on basis path values of a ReLU network, which are invariant to positive rescaling of hidden neurons; [[tsuzuku2019normalized]] derives a normalized sharpness from a PAC-Bayesian second-order bound; and [[petzka2021relative]] weights the Hessian blocks by inner products of parameter rows, obtaining a measure invariant to layerwise and, after feature preprocessing, neuron-wise reparameterizations.

![[The rescaling quotient metric makes the Riemannian Hessian norm invariant]]

![[The standard weight flatness measures are not invariant to positive rescaling of a ReLU network]]

![[PSI-flatness is invariant to positive rescaling of a ReLU network]]

![[Matrix-normalized sharpness is invariant to layerwise rescaling and normalized sharpness improves invariance]]

![[Relative flatness is invariant to neuron-wise and layerwise reparameterization]]

For the quotient construction, [[miyagawa2026symmetry]] gives a chain of results under a smooth function-preserving group action: at an interpolation solution of the square loss, quotient flatness equals the average squared quotient gradient; one-step mean-square quotient linear stability bounds quotient flatness by twice the batch size divided by the learning rate; and, under a local gauge-fixing section with first-layer factorization and gradient-control inequality, nonzero training inputs ($\rho \neq 0$), a balanced local covering condition, a Lipschitz and bounded target, a uniformly bounded quotient model, and local affinity of the quotient model, quotient flatness implies a population square-loss bound.

![[Quotient flatness is the average squared quotient gradient at an interpolation solution]]

![[One-step mean-square quotient linear stability bounds quotient flatness by 2B over eta]]

![[Quotient flatness implies generalization under a balanced local covering condition]]

The empirical evidence for invariant measures is mixed. For the quotient spectral norm of [[rangamani2019scale]], large-batch minima are sharper than small-batch minima on MNIST and CIFAR-10 and have lower test accuracy, but the comparison is across batch sizes and does not test different optimizers or architectures against each other.

![[Large-batch minima are sharper under the rescaling-invariant Riemannian flatness measure]]

For normalized sharpness, [[tsuzuku2019normalized]] reports that it tracks the accuracy gap across random-label training runs on MNIST and CIFAR-10 with Adam more closely than the Hessian trace, but the experiment varies the label noise within fixed architectures and one optimizer.

![[Normalized sharpness correlates with the generalization gap across random-label training runs]]

For relative flatness, [[petzka2021relative]] reports a stronger correlation with the generalization gap than several competing measures across $110$ minima of LeNet5 on CIFAR-10 obtained with different optimizers and hyperparameters, and invariance of the correlation to layerwise reparameterization; the experiment is on one architecture and one dataset.

![[Relative flatness correlates with the generalization gap across optimizers and hyperparameters]]

The negative and mixed results concern settings closer to the question. [[zhang2021why]] finds that changing the optimizer from vanilla SGD to Adam or Entropy-SGD can break the correlation between Hessian-based flatness and generalization while a function-space prior remains correlated; the flatness proxy there is not invariant to rescaling. [[taleghani2026accurate]] specializes relative flatness to convolutional layers with global average pooling and finds positive correlations across modified ResNet-18, VGG-16 and DenseNet-121 models trained with SGD with momentum or AdamW, but the correlation is much weaker for VGG-16 than for the other architectures. [[bennett2026are]] tests raw Hessian trace and relative flatness in two fixed-protocol cohorts of $100$ networks each on MNIST and Fashion-MNIST and finds no multiplicity-corrected association with held-out accuracy, while also showing that function-preserving rescaling changes the raw Hessian trace by up to a factor of $99$ without changing predictions.

![[Adam and Entropy-SGD break the correlation between flatness and generalization]]

![[Convolutional relative flatness correlates with generalization across CNN architectures and optimizers]]

![[Raw Hessian trace and relative flatness do not predict held-out accuracy within fixed-protocol cohorts]]

A separate use of rescaling invariance is to tighten a generalization bound rather than to predict test error from a point measure. [[rouchouse2025nonvacuous]] works in a lifted representation that collapses neuron-wise rescaling symmetries and shows that a tractable deterministic-rescaling proxy typically halves a PAC-Bayes bound on MNIST MLPs and a CIFAR-10 CNN, turning some vacuous bounds into non-vacuous ones. This supports invariance as a tool for bounds, not the claim that an invariant flatness measure predicts test error across optimizers and architectures.

![[The deterministic-rescaling proxy halves PAC-Bayes bounds on MNIST and CIFAR-10]]

Taken together, the results establish that several natural invariant measures exist and that some of them correlate with generalization in particular settings. They do not establish a measure that predicts test error across optimizers and architectures. The theoretical results of [[miyagawa2026symmetry]] require square loss and interpolation and a restrictive local covering condition; the empirical studies vary only one or two factors at a time, and the studies that vary optimizers or architectures more widely report mixed or weaker correlations.

## What a solution would have to show

A positive solution would have to fix a class of invariant measures, a class of architectures, and a class of optimizers, and then show either a theorem or a controlled empirical law. A theorem would need to bound the test loss or generalization gap by the invariant measure under explicit assumptions on the data distribution, target, architecture, loss, and training algorithm, and would have to hold uniformly over the optimizers and architectures in the stated class; the quotient bound of [[miyagawa2026symmetry]] is a template, but its assumptions on the square loss, interpolation, and local covering leave out cross-entropy training and diffuse high-dimensional data. An empirical solution would need to predeclare the invariant measures, train networks with several optimizers and several architectures on the same tasks, vary generalization independently of flatness, and check whether the invariant measure ranks the networks or predicts their test error after the function-preserving symmetries have been removed. It would also need to report the invariance check itself, compare the invariant measure with function-space predictors such as the prior studied by [[zhang2021why]], and state the conditions under which the prediction fails.

As this page's own proposal, not a claim from a cited source, a negative solution would have to show that no measure in a specified class can predict test error across the stated optimizers and architectures, for example by exhibiting pairs of trained networks whose invariant flatness orders them one way and whose test errors order them the other way, or by proving that the relevant invariant quantity is determined by the function and therefore cannot distinguish two different functions with different test error. The results on rescaling alone do not give this, because two parameters related by rescaling compute the same function and have the same test error; a negative result must compare different functions or different training outcomes.

## Approaches tried

- **Quotient geometry.** [[rangamani2019scale]] removes layerwise positive rescaling by passing to a quotient manifold and measures the spectral norm of the Riemannian Hessian there. It proves invariance and reports that large-batch minima are sharper under the measure, but it proves no generalization bound and compares only batch sizes on two datasets.
- **Basis path values.** [[yi2019positively]] replaces weights by basis path values of a ReLU network and defines PSI-flatness on them. It proves invariance and bounds the empirical PSI-flatness in terms of the network's widths and path-value ratios, but the bound is on flatness rather than test error, and the empirical comparison is a single pair of CIFAR-10 models.
- **PAC-Bayes and normalized sharpness.** [[tsuzuku2019normalized]] derives matrix-normalized and row-column normalized sharpness from a PAC-Bayesian analysis; it states that the matrix-normalized version is invariant to layerwise rescaling and describes the row-column version as providing improved invariance. The measure is tested on random-label runs with Adam on MNIST and CIFAR-10; it is not tested across optimizers or across architectures in a controlled comparison.
- **Relative flatness and its convolutional specialization.** [[petzka2021relative]] defines relative flatness, proves its invariance after feature preprocessing, and connects it to feature robustness and a generalization bound under locally constant labels and representative data. Its empirical study varies optimizers and hyperparameters on one architecture; [[taleghani2026accurate]] extends the measure to convolutional layers with global average pooling and finds architecture-dependent correlations across three CNN backbones.
- **Lifted PAC-Bayes bounds.** [[rouchouse2025nonvacuous]] lifts the PAC-Bayes bound to a representation that collapses neuron-wise rescaling and uses a deterministic-rescaling proxy to tighten bounds in practice. The method addresses the bound rather than the prediction of test error from a flatness measure, and its experiments compare bounds for individual models rather than correlations across optimizers and architectures.
- **Empirical stress tests.** [[zhang2021why]] shows that optimizer changes and parameter rescaling can break flatness-generalization correlations for a non-invariant proxy, and [[bennett2026are]] tests raw Hessian trace and relative flatness in fixed-protocol cohorts, finding no multiplicity-corrected association and showing a $99$-fold change of raw Hessian trace under function-preserving rescaling. These results motivate the search for invariant measures but do not settle whether an invariant measure predicts test error across optimizers and architectures.
