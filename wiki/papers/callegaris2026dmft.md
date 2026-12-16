---
type: paper
title: "Dynamical mean-field theory for associative memory with block-correlated patterns"
authors: [Andrea Callegaris, Yoshiyuki Kabashima]
year: 2026
venue: "arXiv preprint arXiv:2610.40060"
arxiv: "2610.40060"
summary: Extends dynamical mean-field theory to associative memories storing independent blocks of correlated binary patterns and analyses retrieval dynamics, re-entrant retrieval and basin selection for hierarchically correlated patterns.
review: draft
---

## What it shows

- Extends the generating-functional dynamical mean-field theory for independent patterns to independent blocks of correlated binary patterns of fixed finite size, where the block-covariance eigenvalues enter the cross-talk noise covariance and the self-feedback coefficients.
- For hierarchically correlated patterns with a nonmonotonic transfer function, finds that increasing the loading can restore retrieval of a target pattern from an imperfect initial state before further loading prevents it, and reproduces the retrieval trajectories and basin geometry in direct simulations.
- Near the lower boundary of this re-entrant region, direct finite networks show stationary saddles with one unstable direction separating coexisting symmetric mixed and target-retrieval states, and DMFT trajectories respond to parameter changes in a way that predicts nearby shifts of the boundary.

## Limits

- The analysis is for binary patterns in blocks of fixed finite size in the thermodynamic limit, with coupled DMFT equations solved numerically and compared with finite networks at the stated parameters; it is not a general capacity formula for all correlated pattern ensembles.
- The asymptotic dynamics of boundary trajectories is left unresolved: direct boundary trajectories remain time dependent over the measured interval, and finite-size networks show additional lower-overlap states consistent with spurious states.
- The model uses a specific nonmonotonic transfer function and Hebbian couplings; the results do not establish how the re-entrant boundary changes under other transfer functions or learning rules.
