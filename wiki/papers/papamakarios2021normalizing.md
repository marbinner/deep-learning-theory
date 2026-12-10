---
type: paper
title: "Normalizing Flows for Probabilistic Modeling and Inference"
authors: ["George Papamakarios", "Eric Nalisnick", "Danilo Jimenez Rezende", "Shakir Mohamed", "Balaji Lakshminarayanan"]
year: 2021
venue: "Journal of Machine Learning Research"
arxiv: "1912.02762"
summary: "A review of normalizing flows: the change-of-variables construction, their expressive power, discrete and continuous-time designs, and their uses in probabilistic modeling and inference."
review: draft
---

## What it shows

- Defines a flow-based model as a base density pushed through a diffeomorphism, and gives the change-of-variables formula for its density (Section 2.1, Eqs. (1)–(4)); it records that the composition of diffeomorphisms is a diffeomorphism and that the log-Jacobian-determinants of a composition add (Section 2.1, Eqs. (5) and (6); Section 3, Eq. (28)).
- Proves that any density that is positive everywhere and has differentiable conditional probabilities can be represented exactly by a flow, by a constructive argument that builds the transformation from the conditional cumulative distribution functions; it says that a flow-based model can express any such distribution even with a uniform base on the open unit cube (Section 2.2, Eqs. (7)–(12)).
- Describes the construction of flows as finite compositions: autoregressive flows, with triangular Jacobians whose determinants cost linear time (Section 3.1, Eqs. (29)–(32)); linear flows (Section 3.2); residual flows, including the contractive kind, whose log-determinant is estimated by a power series (Section 3.3).
- Shows that a composition of $d$ coupling layers, the $i$-th splitting off the first $i-1$ coordinates, is a universal approximator, and states that it is an open problem whether strictly fewer than $O(d)$ coupling layers suffice (Section 3.1.2).
- Defines continuous-time flows by an ordinary differential equation with a velocity field that is uniformly Lipschitz in the state and continuous in time, and states the instantaneous change of variables that gives the evolution of the log-density as minus the trace of the Jacobian (Section 4.1, Eqs. (75)–(80)).
- States the topological constraint of flows: because the transformation is a diffeomorphism, a flow cannot map $\mathbb{R}^d$ to a space of a different topology, and if the target density has disconnected modes the base density must have the same number of them (Section 5.5).

## Limits

- The review proves representational power under positivity and differentiability conditions and says that it "makes no guarantees about the flow's behavior in practice" (Section 3.1); it names the understanding of approximation capabilities for finite samples and finite depth as a direction for future work (Section 7).
- The cost claims are per transformation and count time for the Jacobian determinant, not the cost of training a flow to a given accuracy; the deep flows it describes, such as Glow with 320 sub-transformations, are engineering results it reports and does not analyse (Section 3.4).
- The topological constraint is stated as a consequence of the transformation being a diffeomorphism, with the remedy of latent variables or lifted spaces mentioned; the review does not give a quantitative account of the mass that a flow must place between disconnected modes (Section 5.5).