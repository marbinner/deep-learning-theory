---
type: paper
title: "The Loss Surfaces of Multilayer Networks"
authors: [Anna Choromanska, Mikael Henaff, Michael Mathieu, Gérard Ben Arous, Yann LeCun]
year: 2015
venue: "Proceedings of the Eighteenth International Conference on Artificial Intelligence and Statistics, PMLR 38:192–204, 2015"
arxiv: "1412.0233"
summary: Argues that under independence, redundancy and uniformity the loss of a fully connected rectifier network is the Hamiltonian of a spherical spin glass, and reads its critical points off that model.
review: draft
---

## What it shows

- Writes the output of a fully connected feed-forward network with rectified linear units and one output as a sum over the paths from the inputs to the output, so that the loss becomes a polynomial in the weights whose degree is the number of layers (Section 3.1, Eq. (1)).
- Under three assumptions — that the variables attached to the paths are independent, that the parameterization is redundant, and that the unique weights are spread evenly over the graph of connections — derives that the loss has the form of a centred Gaussian process on the sphere and is the Hamiltonian of a spherical spin glass up to constants and a rescaling of the weights (Section 3.3 and Section 3.4, and Section 10 for the constants). The two assumptions on the parameterization are given quantitative content in Theorem 3.2 and Theorem 3.3, which bound the correlation of the outputs of the reduced and the full network.
- Reads the complexity of the spherical spin glass from the results of [[auffinger2013random]]: the lowest critical values form a band below a threshold energy, and a critical value of index $k$ cannot lie below the level at which the expected number of such critical values vanishes (Section 4).
- Argues that the number of critical points in the band grows exponentially while the number of local minima dominates the number of saddles there, and that reaching the global minimum from a local minimum needs a barrier that grows with the size of the network, so that finding it takes an exponentially long time (Section 4).
- Reports a simulation of the spin glass and of networks with one hidden layer of 25 to 500 units on a downsampled MNIST, in which the spread of the losses at the minima shrinks as the size grows, and the correlation between training and test loss falls with the number of hidden units (Section 5, Table 1).

## Limits

The passage from a network to the Hamiltonian is an approximation, and the paper says so: it drops the dependencies between the variables of different paths, it assumes that the paths are active independently, and it replaces the network by a reduction image whose unique weights are spread uniformly. It also states that no theoretical description of the optimization problem exists for a network with dependencies, under either assumption, so the decoupling is not a step towards rigour but a change of model (Section 3.3). The claim about the number of layers comes from the spin-glass model, not from the network. The experiments are on one hidden layer and a downsampled MNIST, and the scaling of the loss with the number of hidden units is fitted empirically (Section 5.1). The authors conjecture, and do not prove, that stochastic gradient descent and simulated annealing converge to the band of low critical values (Abstract and Section 6).
