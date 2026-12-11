---
type: paper
title: "Introduction to Stochastic Differential Equations for Generative Machine Learning: A Variational Perspective"
authors: [Ole Winther, Paul Jeha, Sander Dieleman, Andriy Mnih, Manfred Opper, Andrea Dittadi]
year: 2026
venue: "arXiv preprint"
arxiv: "2606.31576"
summary: A self-contained introduction to stochastic differential equations for generative modelling that derives the Fokker–Planck equation and uses it to relate ODEs, SDEs and reverse-time SDEs with the same marginals.
review: draft
---

The paper is dated June 2026 and is posted on arXiv; no journal version is recorded. It is an introduction for machine learning readers, not a review, and it says so in its Section 1.

## What it shows

- **Wiener process and Itô SDE.** A Wiener process is defined by independent Gaussian increments from zero with continuous paths, and an SDE writes the infinitesimal change of a state as a drift in time plus a diffusion coefficient times the increment of the Wiener process (Section 2).
- **The Fokker–Planck equation.** The density of the state of an SDE satisfies the Fokker–Planck equation, with a first-order transport term from the drift and a second-order term from the diffusion matrix; for a deterministic ODE the diffusion term vanishes and the equation becomes the continuity equation (Section 4). The equation is derived from the Kramers–Moyal expansion in Appendix A.
- **ODE and SDE with the same marginals.** Adding a diffusion to an ODE changes the drift by a term that exactly cancels the diffusion in the Fokker–Planck equation, so an ODE and an SDE can have the same time-marginals; the same construction run backwards gives the reverse-time SDE of a diffusion model (Section 4.1).
- **Variational training.** The evidence lower bound for a latent SDE is derived, and diffusion, score matching and flow matching are presented as parameterizations of one variational objective (Sections 5 to 7).

## Limits

- The treatment is deliberately informal: the paper says it does not use Itô calculus or the Girsanov theorem directly, and that it shows by Taylor expansion and finite differences, without proof, that the continuous formulation follows from the infinitesimal limit (Section 1).
- It is an introduction, not a review, and it says that it leaves out recent methodological developments such as more efficient samplers and constraints on stochastic processes (Section 1).
- The Fokker–Planck equation is derived under smoothness assumptions on the density and on the drift and diffusion coefficients, which the paper introduces where they occur rather than stating upfront (Section 1 and Appendix A).
- The paper's only experiment is a one-dimensional density-modelling example with small feed-forward networks, used to compare parameterizations; it makes no claim about a trained network beyond that example (Section 8).
