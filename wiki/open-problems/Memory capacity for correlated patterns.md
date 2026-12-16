---
type: open-problem
summary: "How many clusters of memories can an associative network store while reliably retrieving individual patterns within each cluster?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For an associative memory whose stored patterns fall into clusters of correlated patterns, how does the largest number of clusters per neuron that allows reliable retrieval of individual patterns within each cluster depend on the within-cluster correlation, the cluster size, the number and arrangement of clusters, and the dynamics and architecture of the memory?

## The question

In an associative memory with independent random patterns, storage capacity is usually counted as the largest number of stored patterns per neuron for which each pattern is recovered from a nearby or partial cue. Correlated patterns change what can be stored and what retrieval means. [[toya2000bistability]] finds that two symmetric mixed states are stable over a region of the retrieval phase for hierarchical patterns, and [[callegaris2026dmft]] reports that the initial state and the loading determine whether retrieval or a symmetric mixed state is reached. The question of this page asks for the corresponding capacity when the unit of storage is a cluster of correlated memories and the requirement is still successful retrieval of an individual pattern inside a cluster.

No paper read for this page states this question as a precise conjecture with a single formula. The sources study different pieces: equilibrium mixed states in a hierarchical Hopfield network ([[toya2000bistability]]), dynamical access to a descendant pattern from an imperfect initial state ([[callegaris2026dmft]]), the capacity for hidden archetypes represented by correlated example patterns ([[stojnic2026capacity]]), empirical capacity of a dense associative memory on patterns with controlled feature correlation ([[bielmeier2025effects]]), and fixed-point bifurcations of a modern Hopfield network with block-correlated and hierarchical patterns ([[schimmenti2026bifurcation]]).

## What is known

For a classical [[Hopfield network]] with hierarchical two-stage binary patterns and synchronous sign updates, equilibrium statistical mechanics shows that two symmetric mixed states can coexist over a region of the retrieval phase:

![[Two symmetric mixed states coexist in a hierarchical Hopfield network]]

When the same kind of block-correlated hierarchical patterns is driven by parallel dynamics with a nonmonotonic transfer function from an imperfect binary state, dynamical mean-field theory and simulations show that access to an individual descendant can be re-entrant in the loading:

![[Retrieval of a descendant is re-entrant in loading for hierarchical patterns]]

For a Hopfield-Hebbian network whose stored patterns are correlated examples of hidden archetype patterns, Random Duality Theory gives an explicit first-level estimate of the loading threshold at which the archetype is recovered with a small error:

![[First-level random duality estimates the capacity of Hopfield-Hebbian dynamics with correlated patterns]]

On finite-dimensional synthetic and image data, the measured capacity of a dense associative memory depends on the average Hamming separation of the patterns and on feature correlations at fixed separation:

![[Feature correlations reduce dense associative memory capacity at fixed pattern separation]]

For a modern continuous Hopfield network, the convex-dual formulation describes how fixed points localize as the inverse temperature changes. With a block-structured Gram matrix, localization can proceed in two stages, through a block and then to a single pattern, or in one stage when blocks are small:

![[Block correlations give staged localization of modern Hopfield fixed points]]

With infinitely many nested levels and their continuum limit, the selected localization level maximizes a layer free energy, and the passage between levels can be continuous or discontinuous:

![[The localization level of a hierarchical modern Hopfield network maximizes a layer free energy]]

## What a solution would have to show

A solution would have to fix an ensemble of clustered patterns — for example a distribution of latent ancestors or block structure, a cluster size, a within-cluster and between-cluster correlation — and a dynamical rule on a stated [[Recurrent networks|recurrent network]] or [[Modern Hopfield networks|modern Hopfield network]]. It would then have to define successful retrieval of an individual pattern inside a cluster, including the initial condition and the allowed error, and determine the largest cluster loading rate for which retrieval succeeds in the thermodynamic limit, or asymptotic bounds on that rate, as a function of the cluster size, the correlation parameters, the number of patterns per cluster and the dynamics.

The results above leave different parts of this statement open. The equilibrium coexistence of mixed states is a statement about the phase structure of the network rather than a count of retrievable patterns per cluster, and its derivation is heuristic and checked numerically. The re-entrant result concerns target retrieval of one descendant at the tested parameters, and the source leaves the asymptotic dynamics at the upper boundary unresolved. The archetype capacity estimate addresses retrieval of a hidden archetype from its examples, not retrieval of one member of a correlated cluster, and its first lifting level is a heuristic Random Duality Theory estimate. The empirical study measures retrieval on finite-dimensional synthetic and image subsets with a fixed one-update test and shows how capacity depends on separation and feature correlations for those data and that architecture; it leaves a rigorous theoretical explanation to future work. The modern Hopfield bifurcation results locate fixed points and the selected level of localization, but they do not determine the basin from which an initial state reaches a particular pattern or a capacity for individual retrieval from a cluster.

## Approaches tried

**Statistical mechanics of mixed states** ([[toya2000bistability]]). The source extends self-consistent signal-to-noise analysis to two-stage hierarchical patterns, solves the order-parameter equations for small cluster sizes, compares free energies of symmetric mixed states, and supports the coexistence with direct simulations. It addresses the equilibrium competition between symmetric mixed states and the retrieval phase, and leaves the question of dynamically selecting one descendant open.

**Dynamical mean-field theory for correlated blocks** ([[callegaris2026dmft]]). The source extends generating-functional dynamical mean-field theory from independent patterns to independent blocks of correlated binary patterns, keeping the block covariance eigenvalues in the dynamical equations, and compares the resulting trajectories and basin geometry with direct simulations. It describes how, at the tested parameters of block size 3 and correlation 0.61 and for small initial overlaps such as 0.20, an imperfect initial state can reach an individual descendant only in an intermediate loading window for hierarchical patterns with nonmonotonic transfer, and reports stationary saddles found by edge tracking in three finite networks at that lower boundary.

**Random Duality Theory for archetype-example patterns** ([[stojnic2026capacity]]). The source replaces each hidden archetype by several correlated example patterns, casts retrieval of the archetype with small error as a random optimization problem, and evaluates the first level of a lifting scheme to obtain an explicit capacity estimate in the number of examples and the correlation parameter. It compares this estimate with simulations at moderate dimension and discusses its reduction to the independent-pattern case, while leaving higher lifting levels and a rigorous exact capacity open.

**Empirical feature-correlation study** ([[bielmeier2025effects]]). The source constructs datasets of skewed Rademacher and binarized MNIST patterns with controlled average Hamming separation and measures the capacity of a dense associative memory by binary search under a one-update retrieval test. It finds how capacity varies with separation and how feature correlations at fixed separation affect it across polynomial degrees for this finite-dimensional dense associative memory, and leaves a rigorous theoretical explanation to future work.

**Convex-dual bifurcation analysis** ([[schimmenti2026bifurcation]]). The source formulates fixed points of a modern Hopfield network as maxima of a convex-dual functional, analyzes block-structured Gram matrices and infinitely hierarchical nested partitions, and derives when the localization level changes continuously or jumps. It describes the landscape of fixed points and the role of pattern correlation structure in selecting localization levels, and leaves an analysis of the basins of attraction that determine retrieval from an initial condition to future work.
