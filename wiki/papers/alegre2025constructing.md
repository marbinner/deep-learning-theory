---
type: paper
title: "Constructing an Optimal Behavior Basis for the Option Keyboard"
authors: [Lucas N. Alegre, Ana L. C. Bazzan, André Barreto, Bruno C. da Silva]
year: 2025
venue: "NeurIPS 2025"
arxiv: "2505.00787"
summary: "Introduces an algorithm that builds a behavior basis of at most the size of a convex coverage set so the option keyboard is optimal for every linear reward."
review: draft
---

## What it shows

- Formalizes the option keyboard as a meta-policy that chooses state-dependent weight vectors over the successor features of a set of base policies (Sections 2.3 and 2.4, Equations (4) and (7)).
- Defines a convex coverage set as the set of successor-feature vectors of policies optimal for some convex weight over the reward features (Section 3, Equation (6)).
- Proposes Option Keyboard Basis and proves that, under exact policy and meta-policy oracles, it returns a set of base policies of size at most the convex coverage set and a meta-policy that is optimal for every task in the linear reward family (Section 4 and Appendix A.3, Theorem 4.3).
- Proves that the same basis represents the optimal policy of any nonlinear reward whose optimal action at each state is an action of some policy optimal for a linear reward (Proposition 4.4), and reports experiments in Minecart, Highway, FetchPickAndPlace and Item Collection (Section 5).

## Limits

Theorem 4.3 relies on Assumptions 1 and 2 of Appendix A.3, that each queried task is solved exactly and that the meta-policy training finds an optimal meta-policy whenever one exists. The formal optimality guarantee concerns rewards linear in the given features, represented as convex combinations; the extension to nonlinear rewards of Proposition 4.4 requires their optimal policy to switch between actions of linear-reward optimal policies. Computing the basis still queries tasks until all corner weights can be solved.
