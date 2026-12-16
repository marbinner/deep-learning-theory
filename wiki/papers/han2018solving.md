---
type: paper
title: "Solving high-dimensional partial differential equations using deep learning"
authors: [Jiequn Han, Arnulf Jentzen, Weinan E]
year: 2018
venue: "Proceedings of the National Academy of Sciences 115(34), 8505-8510"
arxiv: "1707.02568"
doi: 10.1073/pnas.1718942115
summary: "The deep BSDE method rewrites a semilinear parabolic PDE as a backward stochastic differential equation, approximates its gradient by a stacked multilayer network, and reaches sub-percent errors in one hundred dimensions."
review: draft
---

The paper introduces the deep BSDE method for semilinear parabolic partial differential equations in high dimension. The equation is reformulated, through the nonlinear Feynman–Kac representation, as a backward stochastic differential equation whose solution is the value process of a controlled diffusion; the gradient of the unknown PDE solution is approximated at every time step by a feedforward multilayer network, the sub-networks are stacked over a time discretization of the equation into one deep network, and the parameters are trained by stochastic gradient descent to match the given terminal condition (the Methodology section and Eq. (8)). The examples are the nonlinear Black–Scholes equation with default risk on one hundred assets, a one hundred dimensional linear-quadratic-Gaussian Hamilton–Jacobi–Bellman equation, and the one hundred dimensional Allen–Cahn equation; the paper reports relative errors of 0.46%, 0.17% and 0.30% with runtimes of 1607, 330 and 647 seconds respectively. A further example of one hundred dimensions varies the number of hidden layers per sub-network and reports the relative error against it (Table 1).

## What it shows

- The reformulation: a semilinear parabolic PDE (Eq. (1)) with terminal condition is related to a forward-backward stochastic differential system (Eqs. (2)–(3)), and under suitable regularity assumptions on the coefficients the backward solution satisfies the identity of Eq. (18), with the backward value process the PDE solution along the paths of the forward diffusion and the backward martingale process the diffusion coefficient times the gradient of the solution (Materials and Methods).
- The algorithm: an Euler discretization in time (Eqs. (4)–(6)), a multilayer feedforward network per time step approximating the diffusion coefficient times the gradient of the solution (Eq. (7)), the sub-networks stacked into one deep network whose output approximates the PDE solution at the terminal time, and the expected squared loss on the terminal condition (Eq. (8)) optimized by stochastic gradient descent with the Adam optimizer; the whole network has (H+1)(N-1) free layers when each sub-network has H hidden layers and the time interval is split into N steps.
- The numerical examples in one hundred dimensions: relative errors of 0.46% for the nonlinear Black–Scholes equation with default risk (Figure 1, reference value 57.300 computed by the multilevel Picard method), 0.17% for the Hamilton–Jacobi–Bellman equation (Figure 2, reference value from the explicit formula (14)), and 0.30% for the Allen–Cahn equation (Figure 3, reference value 0.0528 computed by the branching diffusion method), each averaged over five independent runs.
- The effect of depth in one example: for a one hundred dimensional reaction-diffusion equation with an explicit oscillating solution, the mean relative error falls from 2.29% to 0.53% as the number of hidden layers per sub-network grows from 0 to 4 (Table 1).

## Limits

- The paper proves no convergence theorem and gives no error bound of its own: for approximation-error bounds of stochastic approximation algorithms for PDEs and BSDEs it points to references [28, 29, 27] (Materials and Methods). The numerical claims are examples, not guarantees, and the paper says the theoretical framework for why deep networks do this well is still lacking (Introduction).
- The reference values of the examples are themselves computed: the Black–Scholes value by the multilevel Picard method and the Allen–Cahn value by the branching diffusion method, so the reported errors are against approximations, not exact solutions.
- The class of equations is semilinear parabolic PDEs; the paper states that it cannot deal with the quantum many-body problem because of the difficulty of the Pauli exclusion principle (Conclusions).
- The examples are one point in space and one time each; the method is described for a region at the initial time with two extra networks, but no example reports an error on a whole region.