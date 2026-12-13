---
type: framework
summary: "The renormalization group as a coarse-graining scheme, its exact mapping to restricted Boltzmann machines, and what that does and does not say about deep networks."
home: "[[Frameworks]]"
prerequisites: ["[[Restricted Boltzmann machine]]"]
review: draft
---

> [!claim]
> Kadanoff's variational renormalization group is, term for term, the negative of the energy of a restricted Boltzmann machine plus the Hamiltonian of the data: one coarse-graining step is one layer, and in the one-dimensional Ising model the coupling flows as the layers are stacked. The mapping is exact for that architecture; for networks outside it the claim that the layers coarse-grain is a conjecture, supported by one trained stack of restricted Boltzmann machines on the two-dimensional Ising model and by nothing that is proved.

The **renormalization group** (RG) is the set of techniques by which statistical physics extracts the behaviour of a system at large distances from its microscopic description. One step of the procedure integrates out, or averages over, the degrees of freedom at a short distance, and what remains is a new description of the same system in terms of fewer variables at a larger scale. Iterating the step gives a flow on the space of possible descriptions: some features, called relevant, grow under it, and others, called irrelevant, shrink ([[mehta2014exact]], introduction; the coarse-graining itself is Section I). It is not a group in the algebraic sense, since a coarse-graining usually has no inverse, and it is better thought of as a flow on the space of Hamiltonians ([[beny2013deep]], Section 1). The analogy with deep learning is that the layers of a network are the scales: each layer computes a new representation from the one below, and depth is the number of coarse-graining steps.

The framework produces statements of three kinds, and none is a generalization bound. The first is an exact identity for a class of networks: a variational RG transformation is the negative of the energy of a restricted Boltzmann machine plus the Hamiltonian of the data, so a coarse-graining step is a layer and the coarse-grained distribution is the distribution of the hidden layer. The second is an exact construction for a solvable model: for the one-dimensional Ising model the decimation can be carried out in closed form, and a deep network with one layer per step realizes it. The third is a computation time for a marginal over a fixed group of sites in the correlation renormalization ansatz. Beyond these, the evidence is an observation on one trained network, and the general claim that deep learning implements a renormalization group is a conjecture.

## The idea

### Coarse-graining and the variational scheme

A physical system at temperature one is described by a Hamiltonian: a function of the microscopic variables whose exponential gives the probability of a configuration. A coarse-graining introduces new variables, each standing for a block of the old ones, and asks for the Hamiltonian that gives their distribution. In the variational scheme of Kadanoff, the new variables are hidden spins coupled to the visible ones through a transformation that depends on variational parameters; integrating out the visible spins gives a Hamiltonian for the hidden spins, and the parameters are chosen to make the free energy of the coarse system close to that of the original one, which is meant to keep the long-distance observables of the system invariant under the coarse-graining, a condition that in general cannot be met exactly ([[mehta2014exact]], Section I).

### The machine

A restricted Boltzmann machine is a probability model of binary visible and hidden units with an energy that couples each visible unit to each hidden unit and has no interaction within a layer ([[Restricted Boltzmann machine (definition)]]). Given the visible units the hidden units are conditionally independent, and the marginal distribution of the hidden units is again a Boltzmann distribution with a Hamiltonian of its own ([[mehta2014exact]], Section III). Stacking machines, so that the hidden layer of one is the visible layer of the next, gives the deep architecture that the mapping is about ([[mehta2014exact]], Section II).

### The mapping

The observation of Mehta and Schwab is that the two constructions have the same form ([[mehta2014exact]], Section III). The variational transformation that couples visible and hidden spins in the renormalization scheme is the negative of the energy of the machine plus the Hamiltonian of the data, and with that identification the coarse-grained Hamiltonian of the renormalization group is exactly the Hamiltonian of the hidden layer of the machine. One step of variational RG is one layer of the machine, and the marginal of the hidden units is the coarse-grained distribution. The identity is proved in the paper by substituting the identification into the definition of the coarse-grained Hamiltonian, and it does not use the form of the energy, so it holds for any Boltzmann machine.

![[The variational renormalization group transformation is a restricted Boltzmann machine energy]]

The mapping is an identity between two definitions, not a statement about training. An exact RG transformation would require the transformation to satisfy an additional normalization condition, which in general it does not; the machine is instead fitted by minimizing a divergence between the data distribution and its marginal, and the paper is explicit that the two schemes choose their variational approximations differently ([[mehta2014exact]], Sections I–III). What the identity gives is a dictionary: the objects of one scheme are the objects of the other, and a stacked machine is a sequence of coarse-graining steps.

## A worked example

The one-dimensional Ising model is the smallest setting in which the dictionary can be checked line by line, because there the coarse-graining can be carried out exactly. The model is a chain of spins with a ferromagnetic coupling between neighbours, and the coarse-graining decimates every other spin: the remaining spins still interact with their new neighbours, and the hyperbolic tangent of the new coupling is the square of the hyperbolic tangent of the old one. The flow drives the coupling to zero, which is the trivial fixed point of the chain ([[mehta2014exact]], Section IV.1).

![[Decimation in the one-dimensional Ising model is a layer of a deep network]]

The same calculation is a layer of a network: the visible units are the spins of the chain, the hidden units are the decimated spins, and the coupling of the layer is the coupling of the chain after that many decimations. Stacking the layers reproduces the recursion, so the deep architecture computes the renormalization-group flow of the model exactly. The construction also shows its own limit: half of the spins are decimated at each step and do not couple to the hidden layer, so the network describes the chain at the coarser scale but carries no information about the spins that were dropped ([[mehta2014exact]], Section IV.1).

The two-dimensional model has no such closed form, and the evidence there is a trained network. Mehta and Schwab trained a stack of restricted Boltzmann machines with four layers of 1600, 400, 100 and 25 binary units on configurations of a 40 by 40 square lattice just above its critical temperature, where the correlation length is large and block-spin coarse-graining is expected to be a good description. Each hidden unit of the trained network couples to a local block of spins in the layer below, the blocks of a layer are of roughly the same size, and their size grows with the layer; the top layer of 25 spins still reconstructs the large-scale features of a sample. The paper reads this as the network self-organizing into block-spin renormalization, since no locality was built into the architecture ([[mehta2014exact]], Section IV.2).

![[A trained RBM network on the two-dimensional Ising model develops block-spin receptive fields]]

The observation is qualitative: the evidence is the receptive fields and the reconstructions of one trained network at one coupling. The paper says that the effective receptive fields get larger as one moves up the network, which it reads as consistent with what is expected from the successive application of block renormalization ([[mehta2014exact]], Figure 3D), and it reports no flow of couplings.

## What it has explained

**One architecture, exactly.** For a stack of restricted Boltzmann machines the correspondence is not an analogy but an identity, and the depth of the stack is the number of coarse-graining steps. That is what [[The variational renormalization group transformation is a restricted Boltzmann machine energy|the mapping]] establishes, and it is the reason the architecture is the one the rest of the page is about. It also locates the difference between the two schemes in one place, the variational principle that chooses the parameters, rather than in the objects being compared.

**A generative direction.** A related construction reads the renormalization group backwards: the coarse-graining maps are the inverse of the renormalization channel. In the multiscale entanglement renormalization ansatz of physics, a state is built from a coarse description by local maps, one per scale. Bény defines a classical analogue, the correlation renormalization ansatz, in which a distribution on a lattice is generated from a fiducial distribution by local stochastic maps, with a number of parameters linear in the number of sites and a number of scales logarithmic in it ([[beny2013deep]], Section 2). A marginal over a fixed number of sites can then be computed without sampling in a time of order $\exp(k)\log N$, with $k$ the number of sites in the group (the source writes the group size `L`) and $N$ the number of variables of the lattice, which is what makes the ansatz useful for learning.

> [!notation]
> - $N$ — the number of variables of the lattice on which the distribution is defined; the source writes the total number of variables of the original lattice $\Gamma_0$. In this direction the network is a generative model whose layers are the scales, and the renormalization group is a way of writing down a distribution scale by scale.

![[A marginal of the correlation renormalization ansatz costs time linear in the number of scales]]

**A place in information theory.** Lin, Tegmark and Rolnick place the renormalization group within information theory, as a special case of approximate information distillation: the coarse variables are a statistic of the fine ones that keeps what is relevant to a chosen target and discards the rest. They argue that the inference problem of a hierarchical generative process mirrors the process itself, so that a deep network with one layer per step is the efficient way to invert it ([[lin2017why]], Sections III.3 and III.6). This gives the analogy an information-theoretic form and is where the page's subject meets the theory of depth.

**A conjecture.** The step from these statements to deep learning in general is a conjecture, stated by Mehta and Schwab as a suggestion, in the abstract and in Section V, not as a conjecture with conditions: that deep networks implement a generalized renormalization group beyond the Boltzmann machines for which the mapping is exact ([[mehta2014exact]], abstract and Section V).

![[Deep networks implement a generalized renormalization group]]

Four studies since the conjecture was stated bear on it, each on a model where the flow of a trained machine can be compared with the renormalization group of the same model. None of them settles the conjecture, which concerns deep networks beyond the restricted Boltzmann machines studied here; this reading of the four is this article's own, and each source states what it covers: that the conclusions are drawn from a single model and no general conclusion about deep learning follows from them ([[koch2020deep]], Section V; [[koch2020short]], Section I), that the machine flow runs opposite to the renormalization-group flow so that the naive analogy fails ([[iso2018scale]], Sections 4 and 5), and that the divergence does not locate the critical point ([[erdmenger2022]], Section 4).

![[The flow of a trained restricted Boltzmann machine agrees with the renormalization group only at the largest scales of the two-dimensional Ising model]]

A stack of restricted Boltzmann machines trained on samples of the two-dimensional Ising model at its critical temperature reproduces the local bright patches of block-spin coarse-graining, but the temperature of a three-layer stack flows only at the first step and is then fixed, which the source reads as questioning the identification of layers with steps of the renormalization group ([[koch2020deep]], Sections IV and V).

![[The flow of a restricted Boltzmann machine trained on many temperatures runs to the critical temperature of the two-dimensional Ising model, opposite to the renormalization group flow]]

A machine trained on samples at many temperatures generates a flow whose measured temperature runs to the critical temperature, while the renormalization-group flow of the same model runs away from it; the two flows disagree on the direction ([[iso2018scale]], Sections 3 and 4).

![[The Kullback-Leibler divergence from the input distribution increases monotonically with depth in both a random deep network and the decimation renormalization group of the Ising model]]

The Kullback-Leibler divergence from the input distribution increases monotonically with depth both in the decimation renormalization group of the Ising model and in a random deep network, a shared behaviour that does not locate the critical point ([[erdmenger2022]], Sections 2 and 3).

![[On a two-dimensional long-range spin lattice, the flow of a restricted Boltzmann machine and of a stacked restricted Boltzmann network do not reproduce the renormalization group flow of the same model]]

On a long-range spin lattice with inverse-cube couplings, neither a single machine nor a stacked network reproduces the block-spin renormalization group: the correlators show irregular patches that the later layers neither sharpen nor organise, and the temperature of the stack flows the opposite way to the renormalization group's ([[koch2020short]], Sections II and III).

## Where it stops working

- **The exact statements are about restricted Boltzmann machines.** The identity holds for binary visible and hidden units with a Boltzmann energy, and the one-dimensional construction is a chain of such units. Nothing in the mapping says that a network with rectified units, convolutions or attention performs a coarse-graining, and the paper does not claim it ([[mehta2014exact]], Section III).

- **The one-dimensional construction discards half the chain.** The layer decimates every other spin and ignores the rest, so it is not a compression of the whole configuration; the source says so plainly ([[mehta2014exact]], Section IV.1). A network of that form computes the flow of the coupling but does not represent the discarded degrees of freedom.

- **The two-dimensional evidence is one trained network.** The receptive fields and the reconstructions are shown for a single network at a single coupling just above the critical temperature, where block-spin coarse-graining is expected to work; the paper reports no measurement of an RG flow and no comparison with a network trained away from criticality ([[mehta2014exact]], Section IV.2). It is evidence for the analogy, not a test of it.

- **Renormalization needs a target.** Lin, Tegmark and Rolnick argue that the standard procedures of statistical physics are essentially a feature extractor for a supervised target: they say which macroscopic variables matter, and without that choice there is nothing natural about the coarse-graining. They make this point against the reading of renormalization as unsupervised pattern-finding, and note that a generic variational ansatz need not give rise to an RG flow at all ([[lin2017why]], Section III.5). This article connects the point to the mapping above, which takes the data distribution as given and does not choose which of its features are to be preserved.

- **The group is not a group, and the flow is over descriptions.** A coarse-graining step usually has no inverse and steps cannot always be composed, so the object is a flow on the space of Hamiltonians rather than a group action ([[beny2013deep]], Section 1).

- **Nothing here is a guarantee for a trained network.** The framework yields exact identities for a class of models and an exact construction for a solvable one. It does not yield a bound on the error of a trained deep network, a limit theorem for its features, or a test that decides whether a given network is coarse-graining. The conjecture above records the gap, and it is open.
