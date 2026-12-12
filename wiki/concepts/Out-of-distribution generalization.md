---
type: concept
summary: "Performance under shift of the test distribution."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A predictor trained to minimize the training risk can rely on correlations that hold only in the training environments, and the theory of when a training procedure recovers a predictor that works in every environment is a theory of invariance across environments, with provable successes in a linear setting and provable failures of its practical forms.

**Out-of-distribution generalization** is the question of what happens to a trained model when the test data come from a distribution different from the training one. [[tripuraneni2021covariate]] gives the exact theory of covariate shift; [[recht2019imagenet]] measures accuracy drops on replicated test sets of slightly harder images. This page is about the case the theory of [[arjovsky2019invariant]] addresses, where the correlation between the inputs and the label itself changes between the training and the test environments. A correlation that held in the past and is not expected to hold in the same manner in the future is what [[arjovsky2019invariant]] call a spurious correlation, and the question is which correlations of the training data are expected to hold elsewhere. [[arjovsky2019invariant]] prove that in a linear setting a diverse enough set of training environments pins down the predictor that works in every environment, and measure it on Colored MNIST; [[kamath2021invariant]] prove that the practical form of the same objective can pick a predictor that is worse out of distribution than plain training-error minimization, and that invariances found on a set of environments transfer to all of them only under conditions on how the environments are parameterized.

## Intuition

A model trained by minimizing the training error absorbs the correlations the training data exhibit ([[arjovsky2019invariant]], Section 1): when one input feature happens to agree with the label more often than chance in the training environments — a background colour, a texture, a dataset artifact — the training error falls faster if the model uses it, and the model does. The correlation is spurious when it is a fact about how the data were collected rather than about the task: it held in the past and is not expected to hold in the same manner in the future ([[arjovsky2019invariant]], Section 1). A model that leans on it is wrong when the correlation breaks, as it is in the test environment of a Colored MNIST experiment where the direction of the correlation is reversed ([[arjovsky2019invariant]], Section 5).

The way out is to collect the training data from several environments — different sites, times, collection conditions — in which the spurious correlation varies while the stable one does not. [[arjovsky2019invariant]] make this precise with an example: a label that is a linear function of one latent variable, observed through inputs that mix that variable with a second one, has an invariant regression only on the first, and every other regression has coefficients that vary with the environment; the regressions whose coefficients do not depend on the environment are the invariant ones, and the varying (spurious) ones would not generalize to novel test environments (Example 1 of the source). The catch is that invariances found on some training environments need not hold on all environments: [[kamath2021invariant]] give a continuous family of environments where an uncountable number of training environments do not determine the invariances of the whole family (Proposition 7), and show that for any hope of transferring the invariances the training environments must contain a representative set of the family. The theory below says when a set of training environments is enough to pin the invariant predictor down, and the critique says what can go wrong when it is not.

## The smallest model that shows it

Both source papers state their theory in a linear setting: a latent linear target with noise independent of the signal ([[Latent linear target with independent noise]]), the linear representation of Theorem 9, and the two-bit environments of [[kamath2021invariant]], which are functions of two bits. Neither paper compares this setting with a nonlinear one. Take the label to be a linear function of a latent variable plus noise independent of it, and the observed inputs to be a linear scramble of that variable with a second one that the noise may be correlated with ([[Latent linear target with independent noise]]). Regress the label on the first input alone: the coefficient is the same in every environment. Regress on both inputs: the coefficient of the second is a function of the environment's noise variance, so it moves with the environment, and a test environment with a small noise variance finds the predictor wrong. Empirical risk minimization on the pooled data grants a large positive coefficient to the second input when the training environments have large noise variance (Example 1 of the source).

The same question on two bits is the smallest model the source gives for the failure of the practical objective. The two-bit environments of [[kamath2021invariant]] abstract Colored MNIST: the label is a fair coin, one input agrees with it with a fixed probability in every environment and a second input with a probability that varies by environment; in the failure example the first agrees with probability $0.9$ ([[Two-bit environments with a spurious input]]). The invariant predictor reads the first input; empirical risk minimization reads both and leans on the second; the scalar variant of invariant risk minimization leans on the second more than empirical risk minimization does, and does worse than both on a test environment where the second input's correlation is reversed. The next section states both results.

## Formal statement

The setting is a set of environments: datasets collected under different conditions that share the same pair of random variables ([[arjovsky2019invariant]], Section 2). The goal is a predictor with small risk in every environment of a set that contains the training ones, which is the [[Out-of-distribution risk]] of the source's $R^{\text{OOD}}$, the maximum over the environments of the risk under each. The property a predictor should have is invariance.

![[Invariant predictor]]

The first result is the positive one: under the linear setting of [[Latent linear target with independent noise]], a diverse enough set of training environments makes the training normal equations determine the invariant predictor.

![[Invariant risk minimization recovers the invariant predictor from enough diverse environments]]

The second is the negative one, on the two-bit environments of [[Two-bit environments with a spurious input]]: the scalar variant of the objective selects a predictor that is not invariant and is worse out of distribution than the one empirical risk minimization selects.

![[Invariant risk minimization can fail to capture invariance on two-bit environments]]

The first result is about when the population objective identifies the invariant predictor; the second is about what the practical scalar form of the same objective selects. A third fact of [[kamath2021invariant]]: even the exact invariant-predictor selection need not pick the best out-of-distribution predictor, because the loss of an invariant predictor need not be invariant across environments (Section 4, Proposition 6), and invariances found on a set of training environments transfer to all environments only under conditions on the parameterization of the environment family — not for a continuous one, and for an analytic one almost always (Section 5, Propositions 7 and 8).

## Evidence and limits

The measurements are on two synthetic problems and one digit dataset. [[arjovsky2019invariant]] report Colored MNIST (Table 1 of the source): with the colour-label correlation reversed in the test environment, an empirical-risk-minimization multilayer perceptron reaches $17.1\%$ test accuracy against $87.4\%$ on the training environments, and the invariant-risk-minimization objective reaches $66.9\%$, below the $73.0\%$ of an oracle that never sees the colour. The source itself notes that the IRM model does not achieve perfect invariance at the tails of its logit distribution, and suspects finite-sample issues.

The theory has the limits its setting imposes. [[arjovsky2019invariant]]'s Theorem 9 is linear: a latent linear target, a linear representation, and environment second moments in linear general position; the number of environments it needs grows linearly in the input dimension for a fixed rank, which the source calls pessimistic. The theorem is about population normal equations, with no sample size in it.

[[kamath2021invariant]]'s failures are constructions, not observations about training: they solve the population objective exactly on small discrete environments. On the original Colored MNIST environments with a fully connected network the practical objective handily outperformed empirical risk minimization on the test loss, though not quite reaching the best possible invariant predictor, and model selection on the training environments picked a predictor notably worse than the null predictor (Section 3.1). What the constructions show is that the objectives do not imply the behaviour, not that training usually exhibits the failure; [[kamath2021invariant]] write that the failure on the two-bit problem "is essentially reproduced with practical optimization of neural networks on Colored-MNIST". The positive counterpart is conditional too: Proposition 8 of the source recovers invariances on all environments from almost any two training environments, but for an analytic parameterization with finite input and label spaces; the case of a realistic set of environments the source leaves open.

One more limit is common to both papers: the set of all environments is an idealization. [[arjovsky2019invariant]] define $R^{\text{OOD}}$ as the maximum over $\mathcal{E}_{\text{all}}$, the set of all possible experimental conditions "both observable and hypothetical" (the source's words, in the spirit of modal realism), and [[kamath2021invariant]] write that "substantial questions remain" on what invariances learned from the training environments say about a larger set of environments. Whether the correlations stable across the collected environments are stable across the uncollected ones is settled by [[arjovsky2019invariant]] only in its linear setting, and [[kamath2021invariant]] leaves the case of more realistic assumptions on the environments open.

## Relation to other ideas

[[Distribution shift]] is the sibling question with an exact theory: there the conditional distribution of the label given the input is fixed and the inputs move, and the cost of the shift is computed in a solvable model. Here the conditional law itself moves, and the question is which part of it is stable. Neither the papers of this page nor those of the sibling page compare the two questions.

The phenomenon the subject is about is [[Shortcut learning]], planned on the [[Generalization]] and [[Phenomena]] hubs: networks rely on easy, spurious features that fail when the distribution shifts. The environment framing of [[arjovsky2019invariant]] is one response to it: the source promotes learning correlations that are stable across training environments, on the ground that they should also hold in novel testing environments.

[[Robust generalization]] is a different response to a different failure, by the pages of the wiki: there the test inputs are perturbed by an adversary within an allowed set around each input, and the question is the sample cost of being right on a whole neighbourhood, computed exactly in a two-Gaussian model. The invariance of [[Sample complexity of invariance]] is a symmetry built into the model, not learned across environments.

The causal reading — an invariant predictor is the causal explanation of the label — is argued in Section 4 of [[arjovsky2019invariant]]: [[kamath2021invariant]] show that the practical scalar form of the objective can pick a predictor that is not invariant, and that even the exact selection can prefer a predictor with a worse worst-case risk.

> [!open]
> What set of training environments is enough to recover the predictor that works on the test distribution, for a realistic family of environments and a nonlinear model, is not answered by the results on this page: the positive theorem is linear, the negative results show the practical objectives can fail, and the transfer result of [[kamath2021invariant]] needs an analytic parameterization.