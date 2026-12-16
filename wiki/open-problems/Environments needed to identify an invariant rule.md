---
type: open-problem
summary: "How many distinct training environments identify a shared nonlinear predictor when each environment varies only a few nuisance factors?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When each training environment changes only a few of the mechanisms that generate the data, how many distinct environments are needed to identify a predictor that is shared across all environments when the predictor may be nonlinear?

> [!notation]
> - $e$ — one environment in a family: a distribution over inputs and labels.

## The question

The question is the one the Open problems hub poses: how many distinct training environments identify a shared nonlinear predictor when each environment varies only a few nuisance factors? No published conjecture states it that precisely, and this page states no conjecture of its own. The sources below make parts of the question precise in different ways: they count environments for linear invariant risk minimization, study when a finite or continuous family of environments identifies invariant predictors under invariant risk minimization, characterize when invariant causal prediction returns causal parents or ancestors, and prove coverage guarantees for nonlinear invariant causal prediction. In this page's reading, what is missing for a single precise statement is a common model of "varies only a few nuisance factors": which mechanisms of a structural causal model each environment is allowed to change, how many of them it changes, what class of nonlinear predictors is considered, and whether identification is exact on population distributions or approximate from finite samples. The page reads "nuisance factors" as environment-dependent mechanisms or features, the sense in which the sparse-mechanism results below use environments; this is the page's terminology, and no cited source uses "nuisance factors" as a formal term.

## What is known

**Linear invariant risk minimization needs many environments in general.** In the linear setting of [[Latent linear target with independent noise]], with training environments in linear general position of degree $r$ as in [[Training environments lie in linear general position]], a rank-$r$ representation satisfies the normal equations of every training environment if and only if it elicits the [[Invariant predictor]] of all environments, provided the number of training environments is greater than $d - r + \frac{d}{r}$:

![[Invariant risk minimization recovers the invariant predictor from enough diverse environments]]

The bound grows linearly in the input dimension $d$ for a fixed rank $r$, and the result is about population normal equations for a linear representation and a linear latent target. It does not count environments for a nonlinear predictor.

**Invariant risk minimization can fail even when the invariant predictors are identified.** On two-bit environments abstracting Colored MNIST, the scalar variant of invariant risk minimization can select a predictor that is not invariant and does worse out of distribution than empirical risk minimization, and adding further environments $(0.1,\beta_e)$ of the same family with $\beta_e<0.28$ does not repair it:

![[Invariant risk minimization can fail to capture invariance on two-bit environments]]

In that example the failure is not a shortage of environments: any two distinct environments of the family identify all invariant predictors, and the same is true for the stationary-predictor set of the scalar variant:

![[Any two distinct two-bit environments identify all invariant predictors]]

**When two environments can suffice.** For finite input and label spaces, if the family of environments has an analytic parameterization, almost every pair of distinct training environments identifies all invariant predictors of the whole family, while for the scalar variant the equality holds for every training parameter set of non-zero Lebesgue measure:

![[Almost any two environments with an analytic parameterization identify all invariant predictors]]

The source contrasts the two: continuity alone is insufficient, while analyticity gives the guarantee of Proposition 8 under its conditions. For a merely continuous parameterization there is a counterexample in which even an uncountable set of training environments fails to identify the invariant predictors of the full family:

![[A continuous environment parameterization can fail to identify all invariant predictors]]

This page's reading of the scope is that these results concern finite input and label spaces and population distributions: Proposition 8 assumes finite spaces, so it does not by itself cover continuous high-dimensional inputs, and the two-bit result is a particular analytic family. The source states an extension to infinite measurable input and label spaces in Appendix E (Proposition 12), under a stronger notion of analyticity (Definition 11), labels bounded in absolute value by a known bound, a training parameter set of non-zero Lebesgue measure, and the squared loss.

**Environments that act on few mechanisms and invariant causal prediction.** In a faithful acyclic causal model with an exogenous environment that is not a parent of the response, the oracle output of invariant causal prediction has a closed form in terms of the causal parents of the response that lie on paths from the environment:

![[The oracle output of invariant causal prediction is determined by the environment's causal descendants]]

The page reads the formula as explaining why invariant causal prediction can be uninformative when environments act on few mechanisms: only parents that are children of the environment, or parents of ancestors of the response that are children of the environment, can appear in the intersection. The source notes that the shortcomings of invariant causal prediction relate to settings where the environments act on too few variables or on uninformative ones (Section 2.2), and that the output can be small or even empty in such settings, even in the population limit.

For nonlinear models, invariant causal prediction tests whether the target is conditionally independent of the environment given a predictor set. In the acyclic structural causal model of [[Acyclic structural causal model with independent noise and no hidden variables]], under the environmental-variable condition, a valid test gives a coverage guarantee for the causal parents:

![[Nonlinear invariant causal prediction contains only causal parents with high probability]]

The source assumes data from several environments and states the guarantee under the test's type I error rate, with no count requirement in the theorem; this page reads it as bounding false inclusion of non-parents and as not answering how many environments are needed to identify a nonlinear predictor. Empirically, the source finds that the performance of the nonlinear tests depends on the causal structure and that achieving high power becomes challenging when the parental set includes more than two variables:

![[Achieving high power in nonlinear invariant causal prediction is challenging when the parental set has more than two variables]]

To address the emptiness of the invariant causal prediction output under sparse mechanism changes, invariant ancestry search takes the union of all minimally invariant sets:

![[Invariant ancestry search returns an invariant superset of invariant causal prediction]]

Thus, when the environment is not a parent of the response, the union of minimally invariant sets is itself invariant, is contained in the causal ancestors of the response, and contains the invariant causal prediction output; it can be strictly larger when that output is small or empty. The result is an oracle statement about a known causal graph or invariance oracle. For data, the source gives an asymptotic guarantee under an invariance test with pointwise asymptotic level and power:

![[Invariant ancestry search recovers its oracle output asymptotically]]

This guarantee is asymptotic: the source proves that the estimated union lies among the causal ancestors with probability at least one minus alpha as the sample size tends to infinity, and notes in Section 8 that finite-sample guarantees and convergence rates are left open. This page reads the theorem as giving no count of environments.

**A binary nonlinear approach under general interventions.** For binary classification with nonlinear multi-environment data, the binary invariant matching property gives a representation whose conditional label distribution is the same in every observed environment, allowing general changes of the structural assignments including interventions on the label:

![[The binary invariant matching property yields an invariant representation under general interventions]]

The source notes that in practice invariance can only be tested on the training environments, so the training set must contain at least two environments. The theorem guarantees invariance over the observed environments only; the source explicitly does not guarantee good prediction in an unseen test environment, and the paper does not claim that two environments identify a unique nonlinear predictor.

## What a solution would have to show

This page's own formulation is that a solution would settle the question in a stated model of the data and the environments, and that such a statement would have to name:

- a data-generating model with a response and observed predictors, in which some mechanisms are shared across environments and the environments change a specified small number of nuisance mechanisms;
- a class of nonlinear predictors (for example, all measurable functions of the observed inputs, or a fixed architecture), and whether the goal is to identify the set of invariant predictors or to select one predictor with a stated risk property;
- an identification criterion, exact on population distributions or approximate from finite samples, and a notion of how the environments are required to differ;
- the number of distinct environments, or a condition on them, that is sufficient for identification, together with a lower bound or counterexample showing that fewer or less diverse environments do not suffice.

These four requirements are the page's synthesis, not a list stated by any cited source.

This page reads the results above as leaving different parts of this out. The linear result of [[arjovsky2019invariant]] gives a sufficient count in its setting but is linear and population-level. The analytic and continuous results of [[kamath2021invariant]] describe when invariance over training environments generalizes to a whole family, but they do not model sparse mechanism changes and, in the finite-space result, rely on analyticity and finite input and label spaces. The causal prediction and ancestry results of [[heinzedeml2018invariant]] and [[mogensen2022ancestry]] concern sets of causal parents or ancestors in a structural causal model, not a nonlinear predictor shared across environments, and the coverage guarantee is about false inclusion of non-parents rather than about identification. The binary invariant matching result of [[goddard2024mining]] guarantees invariance over the observed environments, not prediction in a new environment or a count of environments identifying a unique nonlinear predictor. No source states a conjecture with the exact scope of the question.

## Approaches tried

**Invariant risk minimization in a linear model.** [[arjovsky2019invariant]] proves that in the linear latent-target setting of [[Latent linear target with independent noise]], more than $d - r + \frac{d}{r}$ training environments in linear general position of degree $r$ identify the invariant predictor through a rank-$r$ representation (Theorem 9). It stops at linear representations and population normal equations; the nonlinear case is not covered, and the number of environments grows with the input dimension.

**Invariant risk minimization on small environment families.** [[kamath2021invariant]] studies when invariance over training environments generalizes to a family of environments. It shows that the scalar variant can select a non-invariant predictor even when any two distinct two-bit environments identify all invariant predictors, that analytic parameterizations on finite spaces let almost any two environments identify all invariant predictors, and that a continuous parameterization can fail even with uncountably many training environments. It stops at population distributions and finite input and label spaces for the analytic result, and it notes that on finite samples the set of exactly invariant predictors can be empty.

**Nonlinear invariant causal prediction.** [[heinzedeml2018invariant]] extends invariant causal prediction to nonlinear models through conditional independence tests, gives a coverage guarantee for the true causal parents under a valid test, and compares several tests in simulation and on fertility data. It stops at identifying a subset of causal parents rather than a predictor, its power depends on the causal structure and achieving high power becomes challenging when the parental set includes more than two variables in its experiments, and its coverage guarantee requires a test with controlled type I error on the true parent set.

**Invariant ancestry search under sparse mechanism changes.** [[mogensen2022ancestry]] starts from the observation that invariant causal prediction can be small or empty when environments affect only few mechanisms, characterizes its oracle output, and, when the environment is not a parent of the response, replaces the intersection with the union of minimally invariant sets, which is invariant and contains the invariant causal prediction output. It stops at an oracle statement about a known causal graph or invariance oracle for the main result; its data guarantees are asymptotic and concern causal ancestors, not a nonlinear predictor.

**Binary invariant matching for nonlinear multi-environment classification.** [[goddard2024mining]] defines the binary invariant matching property and proves that a representation built from a coordinate's conditional expectation is invariant over observed environments under general interventions, including interventions on the label. It stops at invariance over the observed environments: the source notes that the training set must contain at least two environments to test invariance, gives no guarantee for prediction in an unseen environment, and does not give a count of environments that identify a unique nonlinear predictor.
