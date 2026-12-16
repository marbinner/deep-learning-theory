---
type: open-problem
summary: "Which set of training rewards is sufficient to learn a representation that supports near-optimal policies for every reward in a given family?"
home: "[[Open problems]]"
prerequisites: ["[[Discounted Markov decision process]]", "[[Successor features]]", "[[Forward-backward representation]]"]
status: open
review: draft
---

> [!open]
> Which set of training rewards, or reward-free features, suffices to obtain a representation from which a near-optimal policy can be selected for every reward in a given family without further interaction with the environment?

## The question

The question asks for a characterization of when a representation built from a set of tasks can support generalization to other tasks in a reward family. The environment is a discounted Markov decision process with fixed dynamics, and the learner either trains on a set of reward functions, learns features and successor features or a forward-backward representation from reward-free data, or optimizes a behavior basis. At test time it receives a new reward in a stated family and must return a policy that is close to optimal. What counts as a solution is a condition on the training set or feature map that is sufficient, and ideally necessary, for a uniform near-optimality guarantee over the family.

The papers below make this concrete in different ways. [[barreto2017successor]] fixes a feature map, trains one policy per training weight vector, and bounds the loss on a new weight vector by its distance to the nearest trained weight vector when rewards are linear in the features. [[alver2022constructing]] asks when a set of as many base policies as features can be optimal for every linear task under generalized policy improvement. [[touati2021learning]] instead asks for a reward-free forward-backward representation whose greedy policies are optimal for every bounded reward, with no linear reward restriction. [[alegre2025constructing]] asks when an option keyboard over a base set of policies can match a convex coverage set for all linear tasks and which nonlinear rewards it can represent.

No cited paper states the exact question of this page as a conjecture, so no conjecture is stated here. A precise statement would need to fix four things: the class of test rewards, the measure of near-optimality (expected discounted return, regret over states, or the expected total reward criterion), the information and compute allowed at test time (evaluating successor features, training a meta-policy, or solving a new task), and the resource being bounded (number of training tasks, feature dimension, sample complexity, or the geometry of task vectors). [[ollivier2025which]] and [[bendib2026improving]] show that the choice of features and the distribution of task vectors affect performance even when the reward family is fixed and linear.

## What is known

The results below cover three regimes: linear rewards with successor features or option keyboards, arbitrary bounded rewards with exact or approximate forward-backward representations, and feature selection or sampling for particular reward models.

**Successor features and generalized policy improvement.** Under a [[Rewards are linear in fixed features|linear reward family]], the action-value function of every policy is the inner product of its [[Successor features]] with the task weight. [[barreto2017successor]] proves a general policy-improvement bound and then specializes it to a bound in terms of the distance to the nearest trained task weight vector:

![[Generalized policy improvement with approximate values]]

![[GPI with successor features is near-optimal for the nearest trained task]]

[[alver2022constructing]] shows that the nearest-task bound is not the only possibility when the transition function is deterministic and the features satisfy the separation condition of a [[Set of independent features]]: one independent policy per feature suffices for optimality on every linear task under the [[Expected total reward criterion]].

![[Independent policies suffice for optimal GPI on all linear tasks]]

The assumptions matter. [[alver2022constructing]] states that a [[Set of independent policies]] need not exist with stochastic transitions, and its theorem guarantees optimality under the [[Expected total reward criterion]], which the source says cannot capture the optimality of the GPI policy in every respect (for example, policies with the same expected total reward in different numbers of time steps). [[barreto2017successor]]'s bound depends on the chosen feature map through its maximum norm and on the distance between weight vectors.

**Forward-backward representations for all bounded rewards.** A [[Forward-backward representation]] factorizes the successor measure of a family of policies using a forward map, a backward map, and task weights, without assuming that rewards are linear in a fixed set of features. [[touati2021learning]] shows that an exact representation gives an optimal policy and action-value function for every bounded reward, and that approximate factorizations inherit a bound proportional to the successor-measure error:

![[Forward-backward representations encode optimal policies for all bounded rewards]]

![[Forward-backward successor-measure error bounds approximate optimality]]

The price is representation capacity. [[touati2021learning]] proves that in a finite state-action space an exact representation exists when the representation dimension is at least the number of state-action pairs, although much smaller dimensions suffice for restricted task collections such as goal reaching on toric grids:

![[Exact forward-backward representations exist in finite state spaces]]

**Choosing a feature basis.** For successor features that project rewards onto a fixed feature subspace, [[ollivier2025which]] analyzes three agnostic downstream reward models in a KL-regularized setting. It expresses the expected regularized return as a reference value plus a feature-dependent trace term up to error of order one over temperature squared, and identifies the features that bring maximal regularized return up to error of order one over temperature squared as the top eigenvectors of the stationary-weighted advantage kernel, equivalently the top extremal directions of the advantage kernel's Rayleigh quotient with respect to the stationary distribution:

![[Expected regularized return of successor features depends on a trace term]]

![[Top eigenvectors of the advantage kernel are the optimal successor features]]

The same paper gives a negative result that rules out a natural surrogate: for two of the three reward models, the expected squared Bellman gap of projected successor features depends only on the number of independent features and not on which subspace they span:

![[Average Bellman gap of successor features depends only on feature count]]

The optimal-feature characterization is asymptotic in the regularization temperature and assumes a fixed feature space; [[ollivier2025which]] states that it gives no algorithm for learning the optimal features and that successor features remain exact only for rewards in their linear span.

**Behavior bases and the option keyboard.** [[alegre2025constructing]] moves beyond using a fixed weight vector at every state by letting a meta-policy select state-dependent weights over the successor features of a base policy set. Under exact policy and meta-policy oracles it builds a behavior basis of no more than the size of a [[Convex coverage set]] that is optimal for every linear task, and it characterizes a class of nonlinear rewards that the same basis can solve:

![[Option Keyboard Basis is optimal for every linear task]]

![[Option keyboard solves nonlinear rewards assembled from linear-reward optimal actions]]

The theorem on linear tasks assumes [[Exact option-keyboard oracles]]. The nonlinear result does not claim optimality for every reward outside the feature span: it requires the optimal action at every state to coincide with an action of some linear-reward optimal policy.

**Task sampling and the behavioral space.** Even for a fixed linear reward family, the distribution of task vectors used during training changes whether the learning signal separates policies. [[bendib2026improving]] defines the [[Behavioral space]] of achievable feature occupancies and proves that uniform sampling from a high-dimensional unit sphere dilutes the expected inter-policy return variance; in its empirical comparison on offline locomotion tasks, sampling task vectors from data-derived subtrajectories improves zero-shot test performance:

![[Uniform task sampling dilutes inter-policy return variance]]

![[Behavioral task sampling improves zero-shot offline RL over uniform sampling]]

The variance result is exact for each feature dimension, while the statement that the variance vanishes as the dimension grows requires the source's additional assumption that the environment is fixed and the covariance eigenvalues along added dimensions tend to zero. The experiments of [[bendib2026improving]] cover three ExoRL locomotion environments, and the paper notes that rewards outside the linear span of the learned features cannot be recovered regardless of task sampling.

**Bases beyond a fixed linear span.** A graph Laplacian defines a state-space basis ordered by smoothness, and [[chandrasekar2026laplacian]] bounds how much the optimal value function changes when a smooth reward is replaced by its reconstruction from the first few eigenvectors:

![[Laplacian basis bounds value error of reconstructed smooth rewards]]

The bound is controlled by the graph total variation of the reward and the first omitted eigenvalue, so any fixed truncated basis leaves some rewards outside its span. [[chandrasekar2026laplacian]] proposes a Laplacian Keyboard that composes options from a learned basis to handle tasks beyond the span, but the paper gives no optimality guarantee for that composition; its experiments on DeepMind Control locomotion tasks are empirical evidence of improved sample efficiency, not a formal coverage result.

## What a solution would have to show

A positive answer would give an algorithm and a bound showing that the policies or successor features built from the training tasks satisfy a stated error tolerance for every reward in the family, with the test-time procedure specified. A negative answer would give a family of environments and reward families on which no training set of the stated size or geometry can yield a near-optimal representation for all member rewards.

For linear reward families, the results of [[barreto2017successor]] leave open how to choose features and training weights so that the nearest-task distance or approximation error is uniformly small, and the exact-optimality result of [[alver2022constructing]] depends on deterministic transitions, independent features, and a scalar expected-total-reward criterion. For bounded nonlinear reward functions, the forward-backward result of [[touati2021learning]] requires an exact representation or controls only the successor-measure error, while [[ollivier2025which]] characterizes optimal features only for three specific reward models in a large-temperature limit and gives no learning algorithm. The option-keyboard theorem of [[alegre2025constructing]] requires exact oracles and its nonlinear extension needs the optimal policy to reuse linear-reward optimal actions state by state. Task-sampling results from [[bendib2026improving]] depend on the behavioral space of the offline data and are tied to linear rewards, and the Laplacian error bound of [[chandrasekar2026laplacian]] covers rewards of bounded graph variation in a finite state space.

## Approaches tried

The successor-feature and GPI approach of [[barreto2017successor]] separates rewards from dynamics through a fixed feature map and bounds transfer by the distance between task weights. It stops at linear rewards and at a nearest-task bound whose quality depends on the feature map and on how densely the weight space is covered.

The independent-policy approach of [[alver2022constructing]] removes the feature-map dependence for linear tasks with deterministic transitions by designing one policy per independent feature. It stops at determinism, the independent-feature condition, and the expected total reward criterion, which the source notes cannot distinguish all aspects of optimality.

The forward-backward approach of [[touati2021learning]] removes both the linear reward restriction and the need to choose reward features in advance. It stops at the need for an exact representation in the theory, at a representation dimension that can be as large as the number of state-action pairs, and at error bounds that depend on how well the learned factorization approximates the successor measure.

The regularized-feature approach of [[ollivier2025which]] identifies which fixed successor-feature subspace is best for three agnostic reward models under KL regularization. It stops at an asymptotic characterization, at reward models that are still linear projections onto the span of the features, and at the absence of an algorithm for learning the optimal basis.

The option-keyboard approach of [[alegre2025constructing]] builds a behavior basis of size at most a convex coverage set and composes base policies with state-independent or state-dependent weights. It stops at exact policy and meta-policy oracles and at linear task optimality for its main theorem, with nonlinear rewards covered only when their optimal actions can be assembled from linear-reward optimal policies.

The behavioral task-sampling approach of [[bendib2026improving]] addresses the distribution of training rewards rather than the feature map, showing that uniform sampling dilutes signals in high dimension and proposing data-derived task vectors. It stops at empirical evidence on offline locomotion benchmarks and at the linear reward assumption of the underlying successor-feature and forward-backward methods.

The graph-Laplacian approach of [[chandrasekar2026laplacian]] chooses a reward basis from the transition graph and composes options hierarchically beyond its linear span. It stops at a value-error bound for rewards of bounded graph variation under a fixed basis and at an empirical hierarchical composition with no formal all-reward guarantee.

No figure illustrates this page: none of the figures listed by `dlt figures` plots generalization across a family of reward functions or the coverage of training tasks, and a figure showing what no cited statement establishes would be original research.
