---
type: concept
summary: "Learning a representation on which the optimal classifier is the same in every training environment, and when that identifies the invariant features."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A predictor is invariant across environments when a representation makes one classifier optimal in all of them; invariant risk minimization recovers such a predictor in a linear setting, but its practical scalar form can select a non-invariant predictor, and even the exact form can choose among invariant predictors one with a worse worst-case risk.

**Invariant prediction across environments** learns a representation on which the same classifier is optimal in every training environment, so that for the squared or cross-entropy loss the conditional expectation of the label given the representation is the same in every environment. It is a response to the failure of ordinary training to generalize when the test distribution differs from the training one: correlations that are specific to a collection of environments are spurious, while correlations shared by all of them may persist in an unseen environment ([[arjovsky2019invariant]], Section 1). The idea has two formal strands that this page brings together. [[arjovsky2019invariant]] define the representation and the objective of **invariant risk minimization** for data from several environments, and [[kamath2021invariant]] analyse what its exact and practical forms select. **Invariant causal prediction** ([[heinzedeml2018invariant]]; [[mogensen2022ancestry]]) instead searches for subsets of observed predictors whose conditional law of the label is the same in every environment and returns their intersection, which need not itself be invariant, and studies when that intersection lies among the causal parents. The broader subject of performance under distribution shift is [[Out-of-distribution generalization]].

## Intuition

The training data of a learning problem often come from several conditions — sites, times, devices, collection procedures — which [[arjovsky2019invariant]] call environments (Section 2). Each environment is a distribution over inputs and labels, and the task is to predict the label in a new environment that need not be one of the training ones. A correlation between an input feature and the label that changes from environment to environment is a candidate for a spurious correlation; a correlation that holds in the same form in every environment is a candidate for a stable one ([[arjovsky2019invariant]], Section 1).

The formal notion is a representation on which the optimal classifier is shared. A representation elicits an invariant predictor when a single classifier is simultaneously optimal for the loss in every environment, as in [[Invariant predictor]]; for the squared loss and the cross-entropy this says that the conditional expectation of the label given the representation is the same in all environments ([[arjovsky2019invariant]], Section 3). The classifier is allowed to be any function of the representation, so invariance is a statement about what the representation keeps, not about a particular linear readout. In Example 1 of [[arjovsky2019invariant]], the regression from the empty set of features into $y$ is invariant but of weak predictive power; the objective below therefore asks for low risk as well as invariance.

Invariant causal prediction asks the same question of the observed predictors: a subset of predictors $A$ is invariant when the label is conditionally independent of the environment given that subset, and the oracle output is the intersection over all invariant subsets, as in [[Invariant predictor set under environments]]. The relation to causation is by a structural causal model in which the mechanism for the label is the same in every environment while other mechanisms may change. Under a faithful acyclic model whose environment is exogenous and not a parent of the response, the oracle output has a closed form in terms of the causal parents of the response that lie on paths from the environment:

![[The oracle output of invariant causal prediction is determined by the environment's causal descendants]]

That formula also shows the failure of invariant causal prediction when the environments act on few mechanisms: only parents that are children of the environment, or parents of affected ancestors of the response, can appear in the intersection, so the output can be small or empty ([[mogensen2022ancestry]], Section 2.2).

## The smallest model that shows it

The smallest model in which both the exact and the practical forms of invariant risk minimization can be computed by hand is the two-bit environment family of [[kamath2021invariant]], an abstraction of Colored MNIST. In each environment the label is a fair coin, one input agrees with it with a fixed probability, and a second input agrees with it with a probability fixed by the environment:

![[Two-bit environments with a spurious input]]

The two inputs are the two coordinates of the observed input, so the smallest setting is a finite problem with four input points and two possible labels (eight input-label pairs), where every population risk and every stationarity equation can be computed by hand. In the motivating instance of [[kamath2021invariant]] (Section 3), the two training environments make the second input the stronger signal in both, and empirical risk minimization uses it; the invariant predictor depends on the first input alone, and a test environment reverses the correlation of the second. The source computes the population losses of the candidates exactly and shows that the exact invariant-predictor selection picks the invariant predictor, while the scalar variant of the objective can pick a non-invariant predictor even when any two distinct environments of the family determine all invariant predictors.

The linear model of [[Latent linear target with independent noise]] is the setting in which the positive theorem is stated: a latent variable determines the label linearly, the observed inputs mix it with a second latent variable that may be correlated with the noise, and the training environments vary the second moments. The theorem below says that, when the environments are diverse enough, satisfying the normal equations on the training environments is equivalent to eliciting the invariant predictor on all environments.

## Formal statement

The common object of the formal statements is a representation that elicits an invariant predictor across a set of environments:

![[Invariant predictor]]

The procedure that [[arjovsky2019invariant]] propose to find one minimizes the risk summed over the training environments, subject to the constraint that the classifier is optimal for the representation in every one of them; its practical form replaces the constraint by a squared gradient penalty around a fixed scalar classifier:

![[Invariant risk minimization objective]]

For invariant causal prediction, the object is instead a predictor set that renders the label conditionally independent of the environment:

![[Invariant predictor set under environments]]

The positive result of [[arjovsky2019invariant]] is a recovery theorem in the linear setting. It assumes a linear latent target with noise independent of the latent signal, a linear representation, and training environments in linear general position of degree equal to the rank of the representation.

![[Invariant risk minimization recovers the invariant predictor from enough diverse environments]]

The theorem is about population normal equations and a linear representation. The number of environments it requires grows with the input dimension, which the source calls pessimistic, and [[arjovsky2019invariant]] leave the formulation of a nonlinear general position condition for future work (Section 4.2). The second positive result concerns invariant causal prediction: under an acyclic structural causal model with jointly independent zero-mean noise and no hidden variables, if the environment is not a parent or descendant of the target and the invariance test controls its type I error rate on the true parent set, the estimated invariant set is contained in the causal parents with probability at least one minus the significance level.

![[Nonlinear invariant causal prediction contains only causal parents with high probability]]

This is a coverage guarantee for the causal parents, not a count of the environments needed to identify a nonlinear predictor. The intersection over all accepted sets can be a strict subset of the parents or empty, and [[mogensen2022ancestry]] study the union of minimally invariant sets as a superset when the environments affect few mechanisms.

## Evidence and limits

The main failure proved on the two-bit environments concerns the scalar variant of invariant risk minimization. The scalar variant, which requires the fixed scalar classifier to be stationary in every training environment, can select a predictor that is not invariant and has worse square loss than empirical risk minimization on a test environment where the spurious correlation is reversed; the practical gradient-penalty approximation of that constraint is IRMv1. Adding any number of further training environments of the same family with second parameter below $0.28$ does not change the selection.

![[Invariant risk minimization can fail to capture invariance on two-bit environments]]

The failure is not a shortage of environments: on the same two-bit family, any two distinct environments identify all invariant predictors, and also the same scalar stationary predictors as the whole family.

![[Any two distinct two-bit environments identify all invariant predictors]]

Thus the gap is between the set of predictors stationary for the scalar form and the set of invariant predictors, not between the training environments and the whole family. A second limitation is that even the exact invariant risk minimization problem can select poorly among invariant predictors. [[kamath2021invariant]] construct a finite family containing more than one invariant predictor, including the two coordinate predictors and the identically zero predictor, where the invariant-predictor set is identified by almost every pair of training environments, yet between the two coordinate predictors the one with lower training loss has worse worst-case risk.

![[Invariant risk minimization can choose an invariant predictor with worse worst-case risk]]

Finally, even when the training environments identify the invariant predictors of a family, that equality depends on how the environment family is parameterized. For a merely continuous parameterization of a family on a finite input and label space, there is an uncountable set of training environments whose invariant predictors differ from those of the whole family:

![[A continuous environment parameterization can fail to identify all invariant predictors]]

Analyticity rules out this failure under the finite-space conditions of the source: almost any two distinct training environments identify all invariant predictors of the whole family, and the equality for the scalar stationary predictors holds for every training parameter set of non-zero measure.

![[Almost any two environments with an analytic parameterization identify all invariant predictors]]

What these results do not provide is a sample complexity or a finite-sample guarantee for learning an invariant predictor: the recovery theorems and failure examples are stated for population risks and linear or finite environments. [[arjovsky2019invariant]] report experiments on synthetic linear data and Colored MNIST with multilayer perceptrons in Section 5, and [[kamath2021invariant]] report experiments on Colored MNIST and discuss finite samples in Sections 3.1 and 6; neither provides a general statistical guarantee from its theorems.

## Relation to other ideas

[[Out-of-distribution generalization]] is the broader subject: performance under a change of test distribution. Invariant prediction is one response to the case in which the conditional law of the label changes because a spurious correlation changes, as opposed to [[Distribution shift]] with a fixed conditional law, where the covariate distribution moves. The pages on [[Domain adaptation theory]] bound the error under a new distribution by a divergence between distributions and the error of a best joint predictor; invariant risk minimization instead asks for a representation whose optimal classifier is shared, without matching the distribution of the representation across environments ([[arjovsky2019invariant]], Section 2 and Appendix C).

[[arjovsky2019invariant]] distinguish invariant risk minimization from typical regularization techniques that enforce known invariances through architectural choices or data augmentation (Section 6).

The causal strand connects invariant prediction to [[Causal representation learning]]. Invariant causal prediction returns a subset of observed predictors and does not posit latent variables ([[heinzedeml2018invariant]]); invariant risk minimization learns a representation and allows the observed inputs to be a scramble of latent variables, which [[arjovsky2019invariant]] formalize with a linear latent target. The open problem [[Environments needed to identify an invariant rule]] asks how many distinct training environments identify a shared nonlinear predictor when each environment varies only a few nuisance factors; the linear theorem, the finite-space propositions, and the causal coverage results on this page leave that question open.
